use std::fs::{self, File, TryLockError};
use std::io;
use std::os::unix::fs::FileTypeExt;
use std::path::{Path, PathBuf};

/// Is there a listening socket at this path?
///
/// Since gluon, a service's pion path *is* the socket clients connect to, rather than a
/// regular file with a ref written into it. Checking the type rather than mere existence
/// is what stops a leftover regular file from an older server being handed back as
/// something connectable.
fn is_socket(path: &Path) -> io::Result<bool> {
	match fs::metadata(path) {
		Ok(meta) => Ok(meta.file_type().is_socket()),
		Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
		Err(error) => Err(error),
	}
}

fn lock_path(dir: &Path) -> PathBuf {
	let mut lock = dir.as_os_str().to_owned();
	lock.push(".lock");
	lock.into()
}

/// Check if a lockfile exists and is actively held by another process.
fn is_locked(dir: &Path) -> io::Result<bool> {
	match File::open(lock_path(dir)) {
		Ok(file) => lock_held(file.try_lock()),
		Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
		Err(error) => Err(error),
	}
}

fn lock_held(result: Result<(), TryLockError>) -> io::Result<bool> {
	match result {
		Ok(()) => Ok(false),
		Err(TryLockError::WouldBlock) => Ok(true),
		Err(TryLockError::Error(error)) => Err(error),
	}
}

/// Try to create/open the lockfile and acquire an exclusive lock.
/// Returns the held `File` on success (caller must keep it alive).
fn acquire_lock(dir: &Path) -> Option<File> {
	let lock = lock_path(dir);
	let file = File::create(&lock).ok()?;
	file.try_lock().ok()?;
	Some(file)
}

/// Find the socket path for Stardust XR related services.
/// Use the named STARDUST_INSTANCE or stardust-0 when the variable is unset.
///
/// Both conditions earn their keep: the lock says a server is *alive*, and the socket type
/// says there is something there to connect to. A crashed server leaves the socket behind
/// with the lock released, and an old enough one leaves a regular file.
pub fn find_ref_file(service: &str) -> io::Result<Option<PathBuf>> {
	let Some(runtime) = xdg::BaseDirectories::new().runtime_dir else {
		return Ok(None);
	};
	let instance = std::env::var_os("STARDUST_INSTANCE").unwrap_or_else(|| "stardust-0".into());
	let socket = runtime.join(service).join(instance);
	Ok((is_socket(&socket)? && is_locked(&socket)?).then_some(socket))
}

/// Claim $XDG_RUNTIME_DIR/{service}/{instance} for this process to listen on.
///
/// Makes the service directory if it isn't there, then takes the lockfile beside the path.
///
/// Clears anything already sitting at the path, which the lock makes safe: holding it means
/// nothing else is alive here, so whatever is there is a socket a crashed predecessor left
/// behind. Binding refuses to clobber an existing path — correctly, since it cannot know
/// that — so this is where the corpse gets cleared.
///
/// Returns the path to bind and the held lockfile. Drop the `File` to release the lock.
pub fn create_server_file(service: &str, instance: &str) -> Option<(PathBuf, File)> {
	let service_dir = xdg::BaseDirectories::new().runtime_dir?.join(service);
	if !service_dir.is_dir() {
		fs::create_dir_all(&service_dir).ok()?;
	}

	let path = service_dir.join(instance);
	let lock = acquire_lock(&path)?;
	let _ = fs::remove_file(&path);
	Some((path, lock))
}

/// The path $XDG_RUNTIME_DIR/{service}/{instance} for a service to listen on, creating the
/// service directory if it isn't there.
///
/// Unlike [`create_server_file`] this takes no lock and clears nothing: it is for callers
/// whose binding layer owns the lockfile itself (`strong_ipc::RefFsBinding` does), where
/// taking it here as well would deadlock the process against its own flock — flock is per
/// open file description, so a second handle on the same lock in the same process is still
/// a conflict.
pub fn server_file_path(service: &str, instance: &str) -> Option<PathBuf> {
	let service_dir = xdg::BaseDirectories::new().runtime_dir?.join(service);
	if !service_dir.is_dir() {
		fs::create_dir_all(&service_dir).ok()?;
	}
	Some(service_dir.join(instance))
}

/// Find a free STARDUST_INSTANCE
/// This is done by searching for the first file at $XDG_RUNTIME_DIR/stardust-server/stardust-{n}
/// that either doesn't exist or doesn't have a valid lock
pub fn find_free_instace() -> io::Result<String> {
	let service_dir = xdg::BaseDirectories::new()
		.runtime_dir
		.ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Missing XDG_RUNTIME_DIR"))?
		.join("stardust-server");
	for i in 0..=u32::MAX {
		let instance = format!("stardust-{i}");
		if !is_locked(&service_dir.join(&instance))? {
			return Ok(instance);
		}
	}
	Err(io::Error::new(
		io::ErrorKind::AddrNotAvailable,
		"No free Stardust instance",
	))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn only_lock_contention_proves_another_holder() {
		assert!(!lock_held(Ok(())).unwrap());
		assert!(lock_held(Err(TryLockError::WouldBlock)).unwrap());
		let failure = io::Error::from(io::ErrorKind::PermissionDenied);
		let error = lock_held(Err(TryLockError::Error(failure))).unwrap_err();
		assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
	}
}
