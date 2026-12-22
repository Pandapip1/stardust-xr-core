use std::{ffi::CString, str::FromStr};

use gluon_ipc::Ref;
pub use stardust_xr_protocol::keymap::*;
use stardust_xr_protocol::{dir, types::ResourceLoadError};

pub trait KeymapStoreExt {
	fn connect() -> impl std::future::Future<Output = crate::Result<KeymapStore>> + Send;
	fn exchange_string(
		&self,
		keymap: &str,
	) -> impl std::future::Future<Output = Option<Result<Keymap, KeymapExchangeError>>> + Send;
}
impl KeymapStoreExt for KeymapStore {
	async fn connect() -> crate::Result<KeymapStore> {
		// completely incorrect error, but there isn't really a better one
		let path =
			dir::find_ref_file("stardust-keymap-store")?.ok_or(ResourceLoadError::NotFound)?;
		let handle = Ref::connect(path)
			.await
			// even more incorrect error, but there isn't really a better one
			.map_err(|_| ResourceLoadError::InvalidRef)?;
		// TODO: do proper checks to make sure this is actually a tracked
		Ok(KeymapStore::from_ref(handle))
	}

	async fn exchange_string(&self, keymap: &str) -> Option<Result<Keymap, KeymapExchangeError>> {
		let keymap = CString::from_str(keymap)
			.inspect_err(|err| tracing::error!("invalid keymap string: {err}"))
			.ok()?;
		let file = XkbcommonKeymapFd::new("stardust-fusion-keymap", keymap.as_bytes_with_nul())
			.inspect_err(|err| tracing::error!("failed to create keymap file: {err}"))
			.ok()?;
		self.exchange(file)
			.await
			.inspect_err(|err| tracing::error!("failed to exchange keymap with store: {err}"))
			.ok()
	}
}
