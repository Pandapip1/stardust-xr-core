use gluon_ipc::{Context, Convertable, DataBuilder, DataReader, Handler, REPLY_CODE, RefExt};
use stardust_xr_protocol::{
	camera::{Camera, CameraHandler, View},
	graphics::{
		Extent3D, Format, ImageAspectFlags, ImageCreateFlags, ImageCreateInfo, ImageDescriptor,
		ImageLayout, ImageLease, ImageRef, ImageRefHandler, ImageSubresourceRange, ImageTiling,
		ImageType, ImageUsageFlags, LeaseError, SampleCount, SharingMode, TimelinePoint,
	},
};

#[test]
fn descriptor_preserves_creation_and_subresource_fields() {
	const RGBA8_UNORM: Format = Format { value: 37 };
	const OPTIMAL: ImageTiling = ImageTiling { value: 0 };
	const SAMPLED: ImageUsageFlags = ImageUsageFlags { bits: 1 << 2 };
	const MUTABLE_FORMAT: ImageCreateFlags = ImageCreateFlags { bits: 1 << 3 };
	const UNDEFINED: ImageLayout = ImageLayout { value: 0 };
	const COLOR: ImageAspectFlags = ImageAspectFlags { bits: 1 };
	let descriptor = ImageDescriptor {
		create_info: ImageCreateInfo {
			flags: MUTABLE_FORMAT,
			image_type: ImageType::Dim2D,
			format: RGBA8_UNORM,
			extent: Extent3D {
				width: 64,
				height: 32,
				depth: 1,
			},
			mip_levels: 4,
			array_layers: 6,
			samples: SampleCount::One,
			tiling: OPTIMAL,
			usage: SAMPLED,
			sharing_mode: SharingMode::Concurrent {
				queue_family_indices: vec![0, 1],
			},
			initial_layout: UNDEFINED,
		},
		subresource_range: ImageSubresourceRange {
			aspect_mask: COLOR,
			base_mip_level: 1,
			level_count: 2,
			base_array_layer: 2,
			layer_count: 3,
		},
	};
	let mut data = DataBuilder::new();
	descriptor.write(&mut data).unwrap();
	let message = data.finish(REPLY_CODE);
	let (_, mut reader) = DataReader::from_wire(message.data(), Default::default()).unwrap();
	assert_eq!(ImageDescriptor::read(&mut reader).unwrap(), descriptor);
}

#[derive(Handler)]
struct Image;

impl ImageRefHandler for Image {}

#[derive(Handler)]
struct RenderTarget(tokio::sync::mpsc::UnboundedSender<ImageLease>);

impl CameraHandler for RenderTarget {
	async fn request_draw(
		&self,
		_ctx: Context,
		target: ImageLease,
		_views: Vec<View>,
	) -> Option<LeaseError> {
		self.0.send(target).unwrap();
		Some(LeaseError::Stale)
	}
}

#[tokio::test]
async fn camera_transmits_the_image_and_both_timeline_points_and_returns_rejection() {
	const GENERAL: ImageLayout = ImageLayout { value: 1 };
	const SHADER_READ_ONLY_OPTIMAL: ImageLayout = ImageLayout { value: 5 };
	let image = ImageRef::new_service(Image).unwrap().into_proxy();
	let acquire = TimelinePoint {
		value: u64::MAX - 1,
		layout: GENERAL,
	};
	let release = TimelinePoint {
		value: u64::MAX,
		layout: SHADER_READ_ONLY_OPTIMAL,
	};
	let lease = ImageLease {
		image: image.clone(),
		acquire,
		release,
	};
	let (sender, mut receiver) = tokio::sync::mpsc::unbounded_channel();
	let camera = Camera::new_service(RenderTarget(sender)).unwrap();
	let error = camera
		.proxy()
		.request_draw(lease, Vec::new())
		.await
		.unwrap();
	assert_eq!(error, Some(LeaseError::Stale));
	let received = receiver.try_recv().unwrap();
	assert_eq!(received.image, image);
	assert_eq!(received.acquire, acquire);
	assert_eq!(received.release, release);
}
