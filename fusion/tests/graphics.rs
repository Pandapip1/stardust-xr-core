use gluon_ipc::{Context, Handler, Ref, RefExt, RefFsBinding, ToRef};
use stardust_xr_fusion::client::Client;
use stardust_xr_protocol::{
	audio::AudioInterface,
	client::Client as ProtocolClient,
	dir::{find_free_instace, server_file_path},
	field::FieldInterface,
	graphics::{CAPABILITY_SIZE, GraphicsCapability, GraphicsDevice, GraphicsError, GraphicsGrant},
	lines::LinesInterface,
	model::ModelInterface,
	query::QueryInterface,
	server::{Server, ServerHandler, ServerInterface, ServerInterfaceHandler},
	sky::SkyInterface,
	spatial::{SpatialInterface, SpatialRef},
	spatial_query::SpatialQueryInterface,
	text::TextInterface,
	types::CreateError,
};
use std::{
	env,
	io::{Read, Seek},
	process::Command,
	sync::{
		Arc, Mutex,
		atomic::{AtomicUsize, Ordering},
	},
};

const DEVICE: GraphicsDevice = GraphicsDevice {
	device_uuid: *b"test-device-uuid",
	driver_uuid: *b"test-driver-uuid",
};
const DEFAULT: &str = "stardust-0";
const NAMED: &str = "test-ordinary";
const MISSING: &str = "stardust-1";
const DEFAULT_GRANT: [u8; CAPABILITY_SIZE] = *b"default test graphics capability";
const NAMED_GRANT: [u8; CAPABILITY_SIZE] = *b"one-use test graphics capability";

#[derive(Handler)]
struct Listener {
	requests: Arc<AtomicUsize>,
	grant: [u8; CAPABILITY_SIZE],
}

fn listen(instance: &str, grant: [u8; CAPABILITY_SIZE]) -> (RefFsBinding, Arc<AtomicUsize>) {
	let requests = Arc::new(AtomicUsize::new(0));
	let server = ServerInterface::new_service(Listener {
		requests: requests.clone(),
		grant,
	})
	.unwrap();
	let path = server_file_path("stardust-server", instance).unwrap();
	(server.proxy().bind(path).unwrap(), requests)
}

impl ServerInterfaceHandler for Listener {
	async fn connect(
		&self,
		_ctx: Context,
		client: ProtocolClient,
		_token: Option<String>,
		_prefixes: Vec<String>,
	) -> (Server, SpatialRef) {
		let session = Session {
			client: client.to_ref(),
			requests: self.requests.clone(),
			capability: Mutex::new(Some(GraphicsCapability::from_bytes(self.grant))),
		};
		(
			Server::new_service(session).unwrap().into_proxy(),
			SpatialRef::from_ref(client.to_ref()),
		)
	}

	async fn startup_spatial(&self, _ctx: Context, _token: String) -> Option<SpatialRef> {
		None
	}
}

#[derive(Handler)]
struct Session {
	client: Ref,
	requests: Arc<AtomicUsize>,
	capability: Mutex<Option<GraphicsCapability>>,
}

macro_rules! interface {
	($method:ident, $interface:ident) => {
		async fn $method(&self, _ctx: Context) -> $interface {
			$interface::from_ref(self.client.clone())
		}
	};
}

impl ServerHandler for Session {
	interface!(spatial_interface, SpatialInterface);
	interface!(field_interface, FieldInterface);
	interface!(text_interface, TextInterface);
	interface!(model_interface, ModelInterface);
	interface!(lines_interface, LinesInterface);
	interface!(sky_interface, SkyInterface);
	interface!(audio_interface, AudioInterface);
	interface!(query_interface, QueryInterface);
	interface!(spatial_query_interface, SpatialQueryInterface);

	async fn request_graphics(&self, _ctx: Context) -> GraphicsGrant {
		self.requests.fetch_add(1, Ordering::SeqCst);
		self.capability
			.lock()
			.unwrap()
			.take()
			.ok_or(GraphicsError::Unavailable)
	}

	async fn generate_startup_token(
		&self,
		_ctx: Context,
		_root: SpatialRef,
	) -> Result<String, CreateError> {
		Err(CreateError::InvalidRef)
	}
}

#[tokio::test]
async fn ordinary_connection_leaves_graphics_idle() {
	if env::var_os("FUSION_TEST_RUNTIME").is_none() {
		for selection in [Some(MISSING), Some(NAMED), None] {
			let runtime = tempfile::tempdir().unwrap();
			let mut child = Command::new(env::current_exe().unwrap());
			child
				.arg("--nocapture")
				.env("FUSION_TEST_RUNTIME", runtime.path())
				.env("XDG_RUNTIME_DIR", runtime.path())
				.env_remove("STARDUST_INSTANCE");
			if let Some(name) = selection {
				child.env("STARDUST_INSTANCE", name);
			}
			let output = child.output().unwrap();
			eprintln!("{}", String::from_utf8_lossy(&output.stdout));
			eprintln!("{}", String::from_utf8_lossy(&output.stderr));
			assert!(
				output.status.success(),
				"{selection:?} exited with {}",
				output.status
			);
		}
		return;
	}

	let (_default_binding, default_requests) = listen(DEFAULT, DEFAULT_GRANT);
	let (_named_binding, named_requests) = listen(NAMED, NAMED_GRANT);
	let selection = env::var_os("STARDUST_INSTANCE");
	let (instance, grant, requests, other) = match selection.as_deref() {
		Some(name) if name == MISSING => {
			assert!(
				matches!(
					Client::connect(&[]).await,
					Err(stardust_xr_fusion::Error::NoServerFile)
				),
				"missing explicit instance connected to a live server"
			);
			let socket = server_file_path("stardust-server", MISSING).unwrap();
			let _listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
			let lock = socket.with_extension("lock");
			std::os::unix::fs::symlink(&lock, &lock).unwrap();
			let expected = std::fs::File::open(&lock).unwrap_err().raw_os_error();
			assert_eq!(find_free_instace().unwrap_err().raw_os_error(), expected);
			assert!(matches!(
				Client::connect(&[]).await,
				Err(stardust_xr_fusion::Error::Discovery(error)) if error.raw_os_error() == expected
			));
			return;
		}
		Some(name) if name == NAMED => (NAMED, NAMED_GRANT, named_requests, default_requests),
		None => (DEFAULT, DEFAULT_GRANT, default_requests, named_requests),
		other => panic!("unexpected test selection {other:?}"),
	};
	let mut trace = tempfile::tempfile().unwrap();
	let subscriber = tracing_subscriber::fmt()
		.with_ansi(false)
		.with_max_level(tracing::Level::TRACE)
		.with_writer(trace.try_clone().unwrap())
		.finish();
	let _guard = tracing::subscriber::set_default(subscriber);
	let (client, _root) = Client::connect(&[]).await.unwrap();
	assert_eq!(requests.load(Ordering::SeqCst), 0);

	let request = client.request_graphics(DEVICE).await.unwrap();
	assert_eq!(request.instance(), instance);
	assert_eq!(requests.load(Ordering::SeqCst), 1);
	let debug = format!("{request:?}");
	let (_, device, capability) = request.into_parts();
	assert_eq!(device, DEVICE);
	assert_eq!(format!("{capability:?}"), "GraphicsCapability([redacted])");
	assert_eq!(capability.into_bytes(), grant);

	assert!(matches!(
		client.request_graphics(DEVICE).await,
		Err(stardust_xr_fusion::Error::Graphics(
			GraphicsError::Unavailable
		))
	));
	assert_eq!(requests.load(Ordering::SeqCst), 2);
	assert_eq!(other.load(Ordering::SeqCst), 0);

	trace.rewind().unwrap();
	let mut log = String::new();
	trace.read_to_string(&mut log).unwrap();
	assert!(log.contains("request_graphics"));
	for secret in [&grant[..], &DEVICE.device_uuid, &DEVICE.driver_uuid] {
		let bytes = format!("{secret:?}");
		assert!(!log.contains(&bytes));
		assert!(!debug.contains(&bytes));
	}
}
