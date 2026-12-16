mod configs;
mod management;
pub(crate) mod proto;

use hyper_util::rt::tokio::TokioIo;
use std::path::Path;
use thiserror::Error;
use tokio::net::UnixStream;
use tonic::transport::{Endpoint, Uri};
use tower::service_fn;

#[derive(Debug, Error)]
pub enum ClientError {
    #[error("server connection error")]
    Connect(#[source] tonic::transport::Error),
}

pub struct PCWClient {
    pub configs: configs::Configs,
    pub management: management::Management,
}

impl PCWClient {
    pub async fn connect(uds_path: &'static Path) -> Result<Self, ClientError> {
        let endpoint = Endpoint::from_static("http://localhost");
        let channel = endpoint
            .connect_with_connector(service_fn(move |_: Uri| async move {
                let stream = UnixStream::connect(uds_path).await?;
                Ok::<_, std::io::Error>(TokioIo::new(stream))
            }))
            .await
            .map_err(ClientError::Connect)?;

        Ok(Self {
            configs: configs::Configs::new(channel.clone()),
            management: management::Management::new(channel),
        })
    }
}
