#![allow(unused, clippy::all, private_bounds, private_interfaces)]
use gluon_ipc::Convertable as _;
use tracing::Instrument as _;
pub const EXTERNAL_PROTOCOL: gluon_ipc::ExternalProtocol = gluon_ipc::ExternalProtocol {
    protocol_name: "org.stardustxr.Graphics",
    types: &[
        gluon_ipc::ExternalGluonType {
            name: "GraphicsDevice",
            supported_derives: gluon_ipc::Derives::from_bits_truncate(799u32),
            proxy: None,
        },
        gluon_ipc::ExternalGluonType {
            name: "ImageCreateFlags",
            supported_derives: gluon_ipc::Derives::from_bits_truncate(799u32),
            proxy: None,
        },
        gluon_ipc::ExternalGluonType {
            name: "Format",
            supported_derives: gluon_ipc::Derives::from_bits_truncate(799u32),
            proxy: None,
        },
        gluon_ipc::ExternalGluonType {
            name: "Extent3D",
            supported_derives: gluon_ipc::Derives::from_bits_truncate(799u32),
            proxy: None,
        },
        gluon_ipc::ExternalGluonType {
            name: "ImageTiling",
            supported_derives: gluon_ipc::Derives::from_bits_truncate(799u32),
            proxy: None,
        },
        gluon_ipc::ExternalGluonType {
            name: "ImageUsageFlags",
            supported_derives: gluon_ipc::Derives::from_bits_truncate(799u32),
            proxy: None,
        },
        gluon_ipc::ExternalGluonType {
            name: "ImageLayout",
            supported_derives: gluon_ipc::Derives::from_bits_truncate(799u32),
            proxy: None,
        },
        gluon_ipc::ExternalGluonType {
            name: "ImageCreateInfo",
            supported_derives: gluon_ipc::Derives::from_bits_truncate(798u32),
            proxy: None,
        },
        gluon_ipc::ExternalGluonType {
            name: "ImageAspectFlags",
            supported_derives: gluon_ipc::Derives::from_bits_truncate(799u32),
            proxy: None,
        },
        gluon_ipc::ExternalGluonType {
            name: "ImageSubresourceRange",
            supported_derives: gluon_ipc::Derives::from_bits_truncate(799u32),
            proxy: None,
        },
        gluon_ipc::ExternalGluonType {
            name: "ImageDescriptor",
            supported_derives: gluon_ipc::Derives::from_bits_truncate(798u32),
            proxy: None,
        },
        gluon_ipc::ExternalGluonType {
            name: "TimelinePoint",
            supported_derives: gluon_ipc::Derives::from_bits_truncate(799u32),
            proxy: None,
        },
        gluon_ipc::ExternalGluonType {
            name: "ImageLease",
            supported_derives: gluon_ipc::Derives::from_bits_truncate(30u32),
            proxy: None,
        },
        gluon_ipc::ExternalGluonType {
            name: "GraphicsGrant",
            supported_derives: gluon_ipc::Derives::from_bits_truncate(799u32),
            proxy: Some("proxies::GraphicsGrant"),
        },
        gluon_ipc::ExternalGluonType {
            name: "GraphicsError",
            supported_derives: gluon_ipc::Derives::from_bits_truncate(799u32),
            proxy: None,
        },
        gluon_ipc::ExternalGluonType {
            name: "ImageType",
            supported_derives: gluon_ipc::Derives::from_bits_truncate(799u32),
            proxy: None,
        },
        gluon_ipc::ExternalGluonType {
            name: "SampleCount",
            supported_derives: gluon_ipc::Derives::from_bits_truncate(799u32),
            proxy: None,
        },
        gluon_ipc::ExternalGluonType {
            name: "SharingMode",
            supported_derives: gluon_ipc::Derives::from_bits_truncate(798u32),
            proxy: None,
        },
        gluon_ipc::ExternalGluonType {
            name: "LeaseError",
            supported_derives: gluon_ipc::Derives::from_bits_truncate(799u32),
            proxy: None,
        },
    ],
};
pub mod proxies {
    use super::*;
    pub use crate::graphics::GraphicsGrant;
}
///Vulkan device and driver UUIDs from VkPhysicalDeviceIDProperties.
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct GraphicsDevice {
    pub device_uuid: [u8; 16],
    pub driver_uuid: [u8; 16],
}
impl gluon_ipc::Convertable for GraphicsDevice {
    fn write(
        &self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        self.device_uuid.write(gluon_data)?;
        self.driver_uuid.write(gluon_data)?;
        Ok(())
    }
    fn read(
        gluon_data: &mut gluon_ipc::DataReader,
    ) -> Result<Self, gluon_ipc::ReadError> {
        let device_uuid = gluon_ipc::Convertable::read(gluon_data)?;
        let driver_uuid = gluon_ipc::Convertable::read(gluon_data)?;
        Ok(GraphicsDevice {
            device_uuid,
            driver_uuid,
        })
    }
    fn write_owned(
        self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        self.device_uuid.write_owned(gluon_data)?;
        self.driver_uuid.write_owned(gluon_data)?;
        Ok(())
    }
}
///VkImageCreateFlags bits.
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ImageCreateFlags {
    pub bits: u32,
}
impl gluon_ipc::Convertable for ImageCreateFlags {
    fn write(
        &self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        self.bits.write(gluon_data)?;
        Ok(())
    }
    fn read(
        gluon_data: &mut gluon_ipc::DataReader,
    ) -> Result<Self, gluon_ipc::ReadError> {
        let bits = gluon_ipc::Convertable::read(gluon_data)?;
        Ok(ImageCreateFlags { bits })
    }
    fn write_owned(
        self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        self.bits.write_owned(gluon_data)?;
        Ok(())
    }
}
///VkFormat value.
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Format {
    pub value: i32,
}
impl gluon_ipc::Convertable for Format {
    fn write(
        &self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        self.value.write(gluon_data)?;
        Ok(())
    }
    fn read(
        gluon_data: &mut gluon_ipc::DataReader,
    ) -> Result<Self, gluon_ipc::ReadError> {
        let value = gluon_ipc::Convertable::read(gluon_data)?;
        Ok(Format { value })
    }
    fn write_owned(
        self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        self.value.write_owned(gluon_data)?;
        Ok(())
    }
}
///VkExtent3D in texels.
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Extent3D {
    pub width: u32,
    pub height: u32,
    pub depth: u32,
}
impl gluon_ipc::Convertable for Extent3D {
    fn write(
        &self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        self.width.write(gluon_data)?;
        self.height.write(gluon_data)?;
        self.depth.write(gluon_data)?;
        Ok(())
    }
    fn read(
        gluon_data: &mut gluon_ipc::DataReader,
    ) -> Result<Self, gluon_ipc::ReadError> {
        let width = gluon_ipc::Convertable::read(gluon_data)?;
        let height = gluon_ipc::Convertable::read(gluon_data)?;
        let depth = gluon_ipc::Convertable::read(gluon_data)?;
        Ok(Extent3D { width, height, depth })
    }
    fn write_owned(
        self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        self.width.write_owned(gluon_data)?;
        self.height.write_owned(gluon_data)?;
        self.depth.write_owned(gluon_data)?;
        Ok(())
    }
}
///VkImageTiling value.
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ImageTiling {
    pub value: i32,
}
impl gluon_ipc::Convertable for ImageTiling {
    fn write(
        &self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        self.value.write(gluon_data)?;
        Ok(())
    }
    fn read(
        gluon_data: &mut gluon_ipc::DataReader,
    ) -> Result<Self, gluon_ipc::ReadError> {
        let value = gluon_ipc::Convertable::read(gluon_data)?;
        Ok(ImageTiling { value })
    }
    fn write_owned(
        self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        self.value.write_owned(gluon_data)?;
        Ok(())
    }
}
///VkImageUsageFlags bits.
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ImageUsageFlags {
    pub bits: u32,
}
impl gluon_ipc::Convertable for ImageUsageFlags {
    fn write(
        &self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        self.bits.write(gluon_data)?;
        Ok(())
    }
    fn read(
        gluon_data: &mut gluon_ipc::DataReader,
    ) -> Result<Self, gluon_ipc::ReadError> {
        let bits = gluon_ipc::Convertable::read(gluon_data)?;
        Ok(ImageUsageFlags { bits })
    }
    fn write_owned(
        self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        self.bits.write_owned(gluon_data)?;
        Ok(())
    }
}
///VkImageLayout value.
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ImageLayout {
    pub value: i32,
}
impl gluon_ipc::Convertable for ImageLayout {
    fn write(
        &self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        self.value.write(gluon_data)?;
        Ok(())
    }
    fn read(
        gluon_data: &mut gluon_ipc::DataReader,
    ) -> Result<Self, gluon_ipc::ReadError> {
        let value = gluon_ipc::Convertable::read(gluon_data)?;
        Ok(ImageLayout { value })
    }
    fn write_owned(
        self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        self.value.write_owned(gluon_data)?;
        Ok(())
    }
}
///Value fields of VkImageCreateInfo.
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ImageCreateInfo {
    pub flags: ImageCreateFlags,
    pub image_type: ImageType,
    pub format: Format,
    pub extent: Extent3D,
    pub mip_levels: u32,
    pub array_layers: u32,
    pub samples: SampleCount,
    pub tiling: ImageTiling,
    pub usage: ImageUsageFlags,
    pub sharing_mode: SharingMode,
    pub initial_layout: ImageLayout,
}
impl gluon_ipc::Convertable for ImageCreateInfo {
    fn write(
        &self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        self.flags.write(gluon_data)?;
        self.image_type.write(gluon_data)?;
        self.format.write(gluon_data)?;
        self.extent.write(gluon_data)?;
        self.mip_levels.write(gluon_data)?;
        self.array_layers.write(gluon_data)?;
        self.samples.write(gluon_data)?;
        self.tiling.write(gluon_data)?;
        self.usage.write(gluon_data)?;
        self.sharing_mode.write(gluon_data)?;
        self.initial_layout.write(gluon_data)?;
        Ok(())
    }
    fn read(
        gluon_data: &mut gluon_ipc::DataReader,
    ) -> Result<Self, gluon_ipc::ReadError> {
        let flags = gluon_ipc::Convertable::read(gluon_data)?;
        let image_type = gluon_ipc::Convertable::read(gluon_data)?;
        let format = gluon_ipc::Convertable::read(gluon_data)?;
        let extent = gluon_ipc::Convertable::read(gluon_data)?;
        let mip_levels = gluon_ipc::Convertable::read(gluon_data)?;
        let array_layers = gluon_ipc::Convertable::read(gluon_data)?;
        let samples = gluon_ipc::Convertable::read(gluon_data)?;
        let tiling = gluon_ipc::Convertable::read(gluon_data)?;
        let usage = gluon_ipc::Convertable::read(gluon_data)?;
        let sharing_mode = gluon_ipc::Convertable::read(gluon_data)?;
        let initial_layout = gluon_ipc::Convertable::read(gluon_data)?;
        Ok(ImageCreateInfo {
            flags,
            image_type,
            format,
            extent,
            mip_levels,
            array_layers,
            samples,
            tiling,
            usage,
            sharing_mode,
            initial_layout,
        })
    }
    fn write_owned(
        self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        self.flags.write_owned(gluon_data)?;
        self.image_type.write_owned(gluon_data)?;
        self.format.write_owned(gluon_data)?;
        self.extent.write_owned(gluon_data)?;
        self.mip_levels.write_owned(gluon_data)?;
        self.array_layers.write_owned(gluon_data)?;
        self.samples.write_owned(gluon_data)?;
        self.tiling.write_owned(gluon_data)?;
        self.usage.write_owned(gluon_data)?;
        self.sharing_mode.write_owned(gluon_data)?;
        self.initial_layout.write_owned(gluon_data)?;
        Ok(())
    }
}
///VkImageAspectFlags bits.
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ImageAspectFlags {
    pub bits: u32,
}
impl gluon_ipc::Convertable for ImageAspectFlags {
    fn write(
        &self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        self.bits.write(gluon_data)?;
        Ok(())
    }
    fn read(
        gluon_data: &mut gluon_ipc::DataReader,
    ) -> Result<Self, gluon_ipc::ReadError> {
        let bits = gluon_ipc::Convertable::read(gluon_data)?;
        Ok(ImageAspectFlags { bits })
    }
    fn write_owned(
        self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        self.bits.write_owned(gluon_data)?;
        Ok(())
    }
}
///VkImageSubresourceRange for the shared image.
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ImageSubresourceRange {
    pub aspect_mask: ImageAspectFlags,
    pub base_mip_level: u32,
    pub level_count: u32,
    pub base_array_layer: u32,
    pub layer_count: u32,
}
impl gluon_ipc::Convertable for ImageSubresourceRange {
    fn write(
        &self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        self.aspect_mask.write(gluon_data)?;
        self.base_mip_level.write(gluon_data)?;
        self.level_count.write(gluon_data)?;
        self.base_array_layer.write(gluon_data)?;
        self.layer_count.write(gluon_data)?;
        Ok(())
    }
    fn read(
        gluon_data: &mut gluon_ipc::DataReader,
    ) -> Result<Self, gluon_ipc::ReadError> {
        let aspect_mask = gluon_ipc::Convertable::read(gluon_data)?;
        let base_mip_level = gluon_ipc::Convertable::read(gluon_data)?;
        let level_count = gluon_ipc::Convertable::read(gluon_data)?;
        let base_array_layer = gluon_ipc::Convertable::read(gluon_data)?;
        let layer_count = gluon_ipc::Convertable::read(gluon_data)?;
        Ok(ImageSubresourceRange {
            aspect_mask,
            base_mip_level,
            level_count,
            base_array_layer,
            layer_count,
        })
    }
    fn write_owned(
        self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        self.aspect_mask.write_owned(gluon_data)?;
        self.base_mip_level.write_owned(gluon_data)?;
        self.level_count.write_owned(gluon_data)?;
        self.base_array_layer.write_owned(gluon_data)?;
        self.layer_count.write_owned(gluon_data)?;
        Ok(())
    }
}
///Image creation data and accessible subresources.
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ImageDescriptor {
    pub create_info: ImageCreateInfo,
    pub subresource_range: ImageSubresourceRange,
}
impl gluon_ipc::Convertable for ImageDescriptor {
    fn write(
        &self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        self.create_info.write(gluon_data)?;
        self.subresource_range.write(gluon_data)?;
        Ok(())
    }
    fn read(
        gluon_data: &mut gluon_ipc::DataReader,
    ) -> Result<Self, gluon_ipc::ReadError> {
        let create_info = gluon_ipc::Convertable::read(gluon_data)?;
        let subresource_range = gluon_ipc::Convertable::read(gluon_data)?;
        Ok(ImageDescriptor {
            create_info,
            subresource_range,
        })
    }
    fn write_owned(
        self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        self.create_info.write_owned(gluon_data)?;
        self.subresource_range.write_owned(gluon_data)?;
        Ok(())
    }
}
///Timeline semaphore value and image layout at the handoff.
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TimelinePoint {
    pub value: u64,
    pub layout: ImageLayout,
}
impl gluon_ipc::Convertable for TimelinePoint {
    fn write(
        &self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        self.value.write(gluon_data)?;
        self.layout.write(gluon_data)?;
        Ok(())
    }
    fn read(
        gluon_data: &mut gluon_ipc::DataReader,
    ) -> Result<Self, gluon_ipc::ReadError> {
        let value = gluon_ipc::Convertable::read(gluon_data)?;
        let layout = gluon_ipc::Convertable::read(gluon_data)?;
        Ok(TimelinePoint { value, layout })
    }
    fn write_owned(
        self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        self.value.write_owned(gluon_data)?;
        self.layout.write_owned(gluon_data)?;
        Ok(())
    }
}
///Exclusive use of an image from acquire through release. The previous release must precede acquire, and acquire must precede release.
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct ImageLease {
    pub image: ImageRef,
    pub acquire: TimelinePoint,
    pub release: TimelinePoint,
}
impl gluon_ipc::Convertable for ImageLease {
    fn write(
        &self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        self.image.write(gluon_data)?;
        self.acquire.write(gluon_data)?;
        self.release.write(gluon_data)?;
        Ok(())
    }
    fn read(
        gluon_data: &mut gluon_ipc::DataReader,
    ) -> Result<Self, gluon_ipc::ReadError> {
        let image = gluon_ipc::Convertable::read(gluon_data)?;
        let acquire = gluon_ipc::Convertable::read(gluon_data)?;
        let release = gluon_ipc::Convertable::read(gluon_data)?;
        Ok(ImageLease {
            image,
            acquire,
            release,
        })
    }
    fn write_owned(
        self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        self.image.write_owned(gluon_data)?;
        self.acquire.write_owned(gluon_data)?;
        self.release.write_owned(gluon_data)?;
        Ok(())
    }
}
///Terminal error opening a graphics connection.
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum GraphicsError {
    Unavailable,
    DeviceMismatch,
    DriverMismatch,
    CapabilityCreationFailed,
    InvalidCapability,
    ReplayedCapability,
    SessionDisconnected,
    SessionMismatch,
    InstanceMismatch,
}
impl gluon_ipc::Convertable for GraphicsError {
    fn write(
        &self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        match self {
            GraphicsError::Unavailable => {
                gluon_data.write_u16(0u16)?;
            }
            GraphicsError::DeviceMismatch => {
                gluon_data.write_u16(1u16)?;
            }
            GraphicsError::DriverMismatch => {
                gluon_data.write_u16(2u16)?;
            }
            GraphicsError::CapabilityCreationFailed => {
                gluon_data.write_u16(3u16)?;
            }
            GraphicsError::InvalidCapability => {
                gluon_data.write_u16(4u16)?;
            }
            GraphicsError::ReplayedCapability => {
                gluon_data.write_u16(5u16)?;
            }
            GraphicsError::SessionDisconnected => {
                gluon_data.write_u16(6u16)?;
            }
            GraphicsError::SessionMismatch => {
                gluon_data.write_u16(7u16)?;
            }
            GraphicsError::InstanceMismatch => {
                gluon_data.write_u16(8u16)?;
            }
        };
        Ok(())
    }
    fn read(
        gluon_data: &mut gluon_ipc::DataReader,
    ) -> Result<Self, gluon_ipc::ReadError> {
        Ok(
            match gluon_data.read_u16()? {
                0u16 => GraphicsError::Unavailable,
                1u16 => GraphicsError::DeviceMismatch,
                2u16 => GraphicsError::DriverMismatch,
                3u16 => GraphicsError::CapabilityCreationFailed,
                4u16 => GraphicsError::InvalidCapability,
                5u16 => GraphicsError::ReplayedCapability,
                6u16 => GraphicsError::SessionDisconnected,
                7u16 => GraphicsError::SessionMismatch,
                8u16 => GraphicsError::InstanceMismatch,
                v => return Err(gluon_ipc::ReadError::UnknownEnumVariant(v)),
            },
        )
    }
    fn write_owned(
        self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        match self {
            GraphicsError::Unavailable => {
                gluon_data.write_u16(0u16)?;
            }
            GraphicsError::DeviceMismatch => {
                gluon_data.write_u16(1u16)?;
            }
            GraphicsError::DriverMismatch => {
                gluon_data.write_u16(2u16)?;
            }
            GraphicsError::CapabilityCreationFailed => {
                gluon_data.write_u16(3u16)?;
            }
            GraphicsError::InvalidCapability => {
                gluon_data.write_u16(4u16)?;
            }
            GraphicsError::ReplayedCapability => {
                gluon_data.write_u16(5u16)?;
            }
            GraphicsError::SessionDisconnected => {
                gluon_data.write_u16(6u16)?;
            }
            GraphicsError::SessionMismatch => {
                gluon_data.write_u16(7u16)?;
            }
            GraphicsError::InstanceMismatch => {
                gluon_data.write_u16(8u16)?;
            }
        };
        Ok(())
    }
}
///VkImageType dimensionality.
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ImageType {
    Dim1D,
    Dim2D,
    Dim3D,
}
impl gluon_ipc::Convertable for ImageType {
    fn write(
        &self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        match self {
            ImageType::Dim1D => {
                gluon_data.write_u16(0u16)?;
            }
            ImageType::Dim2D => {
                gluon_data.write_u16(1u16)?;
            }
            ImageType::Dim3D => {
                gluon_data.write_u16(2u16)?;
            }
        };
        Ok(())
    }
    fn read(
        gluon_data: &mut gluon_ipc::DataReader,
    ) -> Result<Self, gluon_ipc::ReadError> {
        Ok(
            match gluon_data.read_u16()? {
                0u16 => ImageType::Dim1D,
                1u16 => ImageType::Dim2D,
                2u16 => ImageType::Dim3D,
                v => return Err(gluon_ipc::ReadError::UnknownEnumVariant(v)),
            },
        )
    }
    fn write_owned(
        self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        match self {
            ImageType::Dim1D => {
                gluon_data.write_u16(0u16)?;
            }
            ImageType::Dim2D => {
                gluon_data.write_u16(1u16)?;
            }
            ImageType::Dim3D => {
                gluon_data.write_u16(2u16)?;
            }
        };
        Ok(())
    }
}
///VkSampleCountFlagBits sample count.
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SampleCount {
    One,
    Two,
    Four,
    Eight,
    Sixteen,
    ThirtyTwo,
    SixtyFour,
}
impl gluon_ipc::Convertable for SampleCount {
    fn write(
        &self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        match self {
            SampleCount::One => {
                gluon_data.write_u16(0u16)?;
            }
            SampleCount::Two => {
                gluon_data.write_u16(1u16)?;
            }
            SampleCount::Four => {
                gluon_data.write_u16(2u16)?;
            }
            SampleCount::Eight => {
                gluon_data.write_u16(3u16)?;
            }
            SampleCount::Sixteen => {
                gluon_data.write_u16(4u16)?;
            }
            SampleCount::ThirtyTwo => {
                gluon_data.write_u16(5u16)?;
            }
            SampleCount::SixtyFour => {
                gluon_data.write_u16(6u16)?;
            }
        };
        Ok(())
    }
    fn read(
        gluon_data: &mut gluon_ipc::DataReader,
    ) -> Result<Self, gluon_ipc::ReadError> {
        Ok(
            match gluon_data.read_u16()? {
                0u16 => SampleCount::One,
                1u16 => SampleCount::Two,
                2u16 => SampleCount::Four,
                3u16 => SampleCount::Eight,
                4u16 => SampleCount::Sixteen,
                5u16 => SampleCount::ThirtyTwo,
                6u16 => SampleCount::SixtyFour,
                v => return Err(gluon_ipc::ReadError::UnknownEnumVariant(v)),
            },
        )
    }
    fn write_owned(
        self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        match self {
            SampleCount::One => {
                gluon_data.write_u16(0u16)?;
            }
            SampleCount::Two => {
                gluon_data.write_u16(1u16)?;
            }
            SampleCount::Four => {
                gluon_data.write_u16(2u16)?;
            }
            SampleCount::Eight => {
                gluon_data.write_u16(3u16)?;
            }
            SampleCount::Sixteen => {
                gluon_data.write_u16(4u16)?;
            }
            SampleCount::ThirtyTwo => {
                gluon_data.write_u16(5u16)?;
            }
            SampleCount::SixtyFour => {
                gluon_data.write_u16(6u16)?;
            }
        };
        Ok(())
    }
}
///VkSharingMode and the queue families for concurrent access.
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SharingMode {
    Exclusive,
    Concurrent { queue_family_indices: Vec<u32> },
}
impl gluon_ipc::Convertable for SharingMode {
    fn write(
        &self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        match self {
            SharingMode::Exclusive => {
                gluon_data.write_u16(0u16)?;
            }
            SharingMode::Concurrent { queue_family_indices } => {
                gluon_data.write_u16(1u16)?;
                queue_family_indices.write(gluon_data)?;
            }
        };
        Ok(())
    }
    fn read(
        gluon_data: &mut gluon_ipc::DataReader,
    ) -> Result<Self, gluon_ipc::ReadError> {
        Ok(
            match gluon_data.read_u16()? {
                0u16 => SharingMode::Exclusive,
                1u16 => {
                    let queue_family_indices = gluon_ipc::Convertable::read(gluon_data)?;
                    SharingMode::Concurrent {
                        queue_family_indices,
                    }
                }
                v => return Err(gluon_ipc::ReadError::UnknownEnumVariant(v)),
            },
        )
    }
    fn write_owned(
        self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        match self {
            SharingMode::Exclusive => {
                gluon_data.write_u16(0u16)?;
            }
            SharingMode::Concurrent { queue_family_indices } => {
                gluon_data.write_u16(1u16)?;
                queue_family_indices.write_owned(gluon_data)?;
            }
        };
        Ok(())
    }
}
///Reason the server rejected an image lease before submission.
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum LeaseError {
    ForeignImage,
    InvalidOrder,
    Duplicate,
    Stale,
    Overlapping,
}
impl gluon_ipc::Convertable for LeaseError {
    fn write(
        &self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        match self {
            LeaseError::ForeignImage => {
                gluon_data.write_u16(0u16)?;
            }
            LeaseError::InvalidOrder => {
                gluon_data.write_u16(1u16)?;
            }
            LeaseError::Duplicate => {
                gluon_data.write_u16(2u16)?;
            }
            LeaseError::Stale => {
                gluon_data.write_u16(3u16)?;
            }
            LeaseError::Overlapping => {
                gluon_data.write_u16(4u16)?;
            }
        };
        Ok(())
    }
    fn read(
        gluon_data: &mut gluon_ipc::DataReader,
    ) -> Result<Self, gluon_ipc::ReadError> {
        Ok(
            match gluon_data.read_u16()? {
                0u16 => LeaseError::ForeignImage,
                1u16 => LeaseError::InvalidOrder,
                2u16 => LeaseError::Duplicate,
                3u16 => LeaseError::Stale,
                4u16 => LeaseError::Overlapping,
                v => return Err(gluon_ipc::ReadError::UnknownEnumVariant(v)),
            },
        )
    }
    fn write_owned(
        self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        match self {
            LeaseError::ForeignImage => {
                gluon_data.write_u16(0u16)?;
            }
            LeaseError::InvalidOrder => {
                gluon_data.write_u16(1u16)?;
            }
            LeaseError::Duplicate => {
                gluon_data.write_u16(2u16)?;
            }
            LeaseError::Stale => {
                gluon_data.write_u16(3u16)?;
            }
            LeaseError::Overlapping => {
                gluon_data.write_u16(4u16)?;
            }
        };
        Ok(())
    }
}
#[derive(Debug, Clone)]
pub struct ImageRef {
    obj: gluon_ipc::Ref,
}
impl gluon_ipc::Convertable for ImageRef {
    fn write(
        &self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        self.obj.write(gluon_data)
    }
    fn read(
        gluon_data: &mut gluon_ipc::DataReader,
    ) -> Result<Self, gluon_ipc::ReadError> {
        let obj = gluon_ipc::Ref::read(gluon_data)?;
        Ok(ImageRef::from_ref(obj))
    }
    fn write_owned(
        self,
        gluon_data: &mut gluon_ipc::DataBuilder,
    ) -> Result<(), gluon_ipc::WriteError> {
        self.obj.write_owned(gluon_data)
    }
}
impl ImageRef {
    const ID: &'static str = "org.stardustxr.Graphics.ImageRef";
}
impl gluon_ipc::Interface for ImageRef {
    const ID: &'static str = Self::ID;
}
///Carries the per-interface bound for [`gluon_ipc::RefExt`]'s handler constructors: only a handler implementing this interface's handler trait can be passed to them.
impl<H: ImageRefHandler> gluon_ipc::HandledBy<H> for ImageRef {}
///A proxy this process made, carrying the handler behind it — see [`gluon_ipc::LocalRef`]. Handed back by [`gluon_ipc::RefExt::new_node`] and [`gluon_ipc::RefExt::new_service`].
pub type ImageRefLocal<H> = gluon_ipc::LocalRef<ImageRef, H>;
///Drops the handler share and keeps the proxy, so a [`gluon_ipc::LocalRef`] goes anywhere this proxy does — including the `impl Into<Self>` parameters generated for typed refs.
impl<H: ImageRefHandler> From<ImageRefLocal<H>> for ImageRef {
    fn from(value: ImageRefLocal<H>) -> ImageRef {
        value.into_proxy()
    }
}
impl gluon_ipc::RefExt for ImageRef {
    fn from_ref(obj: gluon_ipc::Ref) -> ImageRef {
        ImageRef { obj }
    }
}
impl ImageRef {
    ///only use this when you know the ref leads to something implementing this interface, else the consquences are for you to find out
    pub fn from_ref(obj: gluon_ipc::Ref) -> ImageRef {
        ImageRef { obj }
    }
}
impl From<ImageRef> for gluon_ipc::Ref {
    fn from(value: ImageRef) -> Self {
        value.obj
    }
}
impl gluon_ipc::ToRef for ImageRef {
    fn to_ref(&self) -> gluon_ipc::Ref {
        self.obj.clone()
    }
}
impl gluon_ipc::Liveness for ImageRef {
    fn death_notifier(&self) -> gluon_ipc::DeathNotifier {
        gluon_ipc::Liveness::death_notifier(&self.obj)
    }
}
impl std::hash::Hash for ImageRef {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.obj.hash(state);
    }
}
impl PartialEq for ImageRef {
    fn eq(&self, other: &Self) -> bool {
        self.obj == other.obj
    }
}
impl Eq for ImageRef {}
pub trait ImageRefHandler: gluon_ipc::Handler + Send + Sync + 'static {
    fn dispatch_one_way(
        &self,
        transaction_code: u32,
        mut gluon_data: gluon_ipc::DataReader,
        ctx: gluon_ipc::Context,
    ) -> impl Future<Output = Result<(), gluon_ipc::SendError>> + Send + Sync {
        async move {
            match transaction_code {
                _ => {}
            }
            Ok(())
        }
    }
    fn to_node(
        self,
    ) -> Result<
        (gluon_ipc::Node<Self>, gluon_ipc::LocalRef<ImageRef, Self>),
        gluon_ipc::NodeError,
    >
    where
        Self: Sized,
    {
        use gluon_ipc::RefExt;
        ImageRef::new_node(self)
    }
    fn to_service(
        self,
    ) -> Result<gluon_ipc::LocalRef<ImageRef, Self>, gluon_ipc::NodeError>
    where
        Self: Sized,
    {
        use gluon_ipc::RefExt;
        ImageRef::new_service(self)
    }
}
pub mod proxied {
    use super::*;
    ///Single-use graphics grant for this ordinary session and server instance.
    #[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub enum GraphicsGrant {
        Granted { capability: [u8; 32] },
        Denied { error: GraphicsError },
    }
    impl gluon_ipc::Convertable for GraphicsGrant {
        fn write(
            &self,
            gluon_data: &mut gluon_ipc::DataBuilder,
        ) -> Result<(), gluon_ipc::WriteError> {
            match self {
                GraphicsGrant::Granted { capability } => {
                    gluon_data.write_u16(0u16)?;
                    capability.write(gluon_data)?;
                }
                GraphicsGrant::Denied { error } => {
                    gluon_data.write_u16(1u16)?;
                    error.write(gluon_data)?;
                }
            };
            Ok(())
        }
        fn read(
            gluon_data: &mut gluon_ipc::DataReader,
        ) -> Result<Self, gluon_ipc::ReadError> {
            Ok(
                match gluon_data.read_u16()? {
                    0u16 => {
                        let capability = gluon_ipc::Convertable::read(gluon_data)?;
                        GraphicsGrant::Granted {
                            capability,
                        }
                    }
                    1u16 => {
                        let error = gluon_ipc::Convertable::read(gluon_data)?;
                        GraphicsGrant::Denied { error }
                    }
                    v => return Err(gluon_ipc::ReadError::UnknownEnumVariant(v)),
                },
            )
        }
        fn write_owned(
            self,
            gluon_data: &mut gluon_ipc::DataBuilder,
        ) -> Result<(), gluon_ipc::WriteError> {
            match self {
                GraphicsGrant::Granted { capability } => {
                    gluon_data.write_u16(0u16)?;
                    capability.write_owned(gluon_data)?;
                }
                GraphicsGrant::Denied { error } => {
                    gluon_data.write_u16(1u16)?;
                    error.write_owned(gluon_data)?;
                }
            };
            Ok(())
        }
    }
}
