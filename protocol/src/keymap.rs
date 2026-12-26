use std::{error::Error, fmt::Display, io, os::fd::OwnedFd};

pub use crate::protocol::keymap::*;

impl Display for KeymapExchangeError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			KeymapExchangeError::InvalidKeymap => f.write_str("Invalid Keymap"),
		}
	}
}
impl Error for KeymapExchangeError {}

impl XkbcommonKeymapFd {
	pub fn new(name: &str, bytes: &[u8]) -> io::Result<Self> {
		let size = u32::try_from(bytes.len())
			.map_err(|err| io::Error::new(io::ErrorKind::InvalidInput, err))?;
		let fd = keymap_file(name, bytes)?;
		Ok(Self { fd, size })
	}
}

#[cfg(not(target_vendor = "apple"))]
fn keymap_file(name: &str, bytes: &[u8]) -> io::Result<OwnedFd> {
	use rustix::fs::{MemfdFlags, memfd_create};
	use std::{fs::File, io::Write};

	let mut file = File::from(memfd_create(name, MemfdFlags::CLOEXEC)?);
	file.write_all(bytes)?;
	Ok(file.into())
}

#[cfg(target_vendor = "apple")]
fn keymap_file(name: &str, bytes: &[u8]) -> io::Result<OwnedFd> {
	use rustix::{
		fs::ftruncate,
		mm::{MapFlags, ProtFlags, mmap, munmap},
		shm::{self, Mode, OFlags},
	};
	use std::{
		hash::{BuildHasher, RandomState},
		ptr,
	};

	let name = format!("/{:x}", RandomState::new().hash_one(name));
	let fd = shm::open(
		name.as_str(),
		OFlags::CREATE | OFlags::EXCL | OFlags::RDWR,
		Mode::RUSR | Mode::WUSR,
	)?;
	shm::unlink(name.as_str())?;
	if !bytes.is_empty() {
		ftruncate(&fd, bytes.len() as u64)?;
		unsafe {
			let addr = mmap(
				ptr::null_mut(),
				bytes.len(),
				ProtFlags::READ | ProtFlags::WRITE,
				MapFlags::SHARED,
				&fd,
				0,
			)?;
			ptr::copy_nonoverlapping(bytes.as_ptr(), addr.cast::<u8>(), bytes.len());
			munmap(addr, bytes.len())?;
		}
	}
	Ok(fd)
}

#[test]
fn anonymous_keymap_preserves_bytes() {
	use rustix::mm::{MapFlags, ProtFlags, mmap, munmap};
	use std::{ptr, slice};

	let bytes = c"xkb_keymap { };".to_bytes_with_nul();
	let keymap = XkbcommonKeymapFd::new("stardust-fusion-keymap", bytes).unwrap();
	assert_eq!(keymap.size as usize, bytes.len());
	let fd = keymap.fd.try_clone().unwrap();
	drop(keymap);
	unsafe {
		let addr = mmap(
			ptr::null_mut(),
			bytes.len(),
			ProtFlags::READ,
			MapFlags::SHARED,
			fd,
			0,
		)
		.unwrap();
		assert_eq!(slice::from_raw_parts(addr.cast::<u8>(), bytes.len()), bytes);
		munmap(addr, bytes.len()).unwrap();
	}
}
