use stardust_xr_protocol::{
	graphics::{GraphicsError, LeaseError},
	model::MaterialParamError,
	query::QueryableError,
	spatial_query::QueryError,
	types::{CreateError, ResourceLoadError},
};
use thiserror::Error;

pub type Result<T> = core::result::Result<T, Error>;

#[derive(Error, Debug)]
pub enum Error {
	#[error("Stardust service discovery failed: {0}")]
	Discovery(#[from] std::io::Error),
	#[error("Could not find the stardust server instance")]
	NoServerFile,
	#[error("Could not connect to the stardust server")]
	ConnectionFailure,

	#[error("Gluon send error: {0}")]
	GluonSend(#[from] gluon_ipc::SendError),
	#[error("Gluon read error: {0}")]
	GluonRead(#[from] gluon_ipc::ReadError),
	#[error("Gluon node error: {0}")]
	GluonNode(#[from] gluon_ipc::NodeError),

	#[error("Create error: {0}")]
	Create(#[from] CreateError),
	#[error("Graphics request failed: {0}")]
	Graphics(#[from] GraphicsError),
	#[error("Image lease rejected: {0}")]
	Lease(#[from] LeaseError),
	#[error("Material param error: {0}")]
	MaterialParam(#[from] MaterialParamError),
	#[error("Resource loading error: {0}")]
	ResourceLoad(#[from] ResourceLoadError),
	#[error("Queryable error: {0}")]
	Queryable(#[from] QueryableError),
	#[error("Query error: {0}")]
	Query(#[from] QueryError),
}
