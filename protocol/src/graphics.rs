use crate::protocol::graphics::proxied::GraphicsGrant as WireGrant;
use std::fmt::{self, Debug, Display};

pub use crate::protocol::graphics::{
	EXTERNAL_PROTOCOL, Extent3D, Format, GraphicsDevice, GraphicsError, ImageAspectFlags,
	ImageCreateFlags, ImageCreateInfo, ImageDescriptor, ImageLayout, ImageLease, ImageRef,
	ImageRefHandler, ImageRefLocal, ImageSubresourceRange, ImageTiling, ImageType, ImageUsageFlags,
	LeaseError, SampleCount, SharingMode, TimelinePoint, proxies,
};

pub const CAPABILITY_SIZE: usize = 32;

pub struct GraphicsCapability([u8; CAPABILITY_SIZE]);

impl GraphicsCapability {
	pub fn from_bytes(bytes: [u8; CAPABILITY_SIZE]) -> Self {
		Self(bytes)
	}

	pub fn into_bytes(self) -> [u8; CAPABILITY_SIZE] {
		self.0
	}
}

impl Debug for GraphicsCapability {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str("GraphicsCapability([redacted])")
	}
}

pub type GraphicsGrant = Result<GraphicsCapability, GraphicsError>;

impl From<WireGrant> for GraphicsGrant {
	fn from(grant: WireGrant) -> Self {
		match grant {
			WireGrant::Granted { capability } => Ok(GraphicsCapability::from_bytes(capability)),
			WireGrant::Denied { error } => Err(error),
		}
	}
}

impl From<GraphicsGrant> for WireGrant {
	fn from(grant: GraphicsGrant) -> Self {
		match grant {
			Ok(capability) => Self::Granted {
				capability: capability.into_bytes(),
			},
			Err(error) => Self::Denied { error },
		}
	}
}

impl std::error::Error for GraphicsError {}

impl Display for GraphicsError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str(match self {
			Self::Unavailable => "Graphics unavailable",
			Self::DeviceMismatch => "Vulkan device UUID mismatch",
			Self::DriverMismatch => "Vulkan driver UUID mismatch",
			Self::CapabilityCreationFailed => "Could not issue a graphics capability",
			Self::InvalidCapability => "Invalid graphics capability",
			Self::ReplayedCapability => "Graphics capability already consumed",
			Self::SessionDisconnected => "Ordinary session disconnected",
			Self::SessionMismatch => "Graphics capability belongs to a different session",
			Self::InstanceMismatch => "Graphics capability belongs to a different server instance",
		})
	}
}

impl std::error::Error for LeaseError {}

impl Display for LeaseError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str(match self {
			Self::ForeignImage => "Image belongs to a different graphics connection",
			Self::InvalidOrder => "Acquire must precede release",
			Self::Duplicate => "Image lease already submitted",
			Self::Stale => "Acquire must follow the previous release",
			Self::Overlapping => "Image already leased",
		})
	}
}
