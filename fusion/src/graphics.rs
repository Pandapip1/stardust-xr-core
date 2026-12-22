pub use stardust_xr_protocol::graphics::*;
use std::{ffi::OsStr, fmt};

pub struct GraphicsRequest<'a> {
	pub(crate) instance: &'a OsStr,
	pub(crate) device: GraphicsDevice,
	pub(crate) capability: GraphicsCapability,
}

impl<'a> GraphicsRequest<'a> {
	pub fn instance(&self) -> &'a OsStr {
		self.instance
	}

	pub fn into_parts(self) -> (&'a OsStr, GraphicsDevice, GraphicsCapability) {
		(self.instance, self.device, self.capability)
	}
}

impl fmt::Debug for GraphicsRequest<'_> {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_struct("GraphicsRequest")
			.field("instance", &self.instance)
			.finish_non_exhaustive()
	}
}
