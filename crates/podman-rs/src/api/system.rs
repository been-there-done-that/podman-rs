use hyper::Method;

use crate::{Error, Podman, models::SystemComponentVersion, uri::Query};

pub struct System<'a> {
    pub(crate) client: &'a Podman,
}

impl System<'_> {
    /// Returns `OK` when the service is reachable.
    pub async fn ping(&self) -> Result<String, Error> {
        let response = self
            .client
            .send(
                Method::GET,
                "_ping",
                &Query::new(),
                Vec::new(),
                http_body_util::Full::new(bytes::Bytes::new()),
            )
            .await?;
        let body = crate::client::collect(response.into_body()).await?;
        Ok(String::from_utf8_lossy(&body).trim().to_owned())
    }

    pub async fn version(&self) -> Result<SystemComponentVersion, Error> {
        self.client
            .json(Method::GET, "version", &Query::new(), None::<&()>)
            .await
    }

    pub async fn info(&self) -> Result<crate::models::LibpodInfo, Error> {
        self.client
            .json(Method::GET, "info", &Query::new(), None::<&()>)
            .await
    }
}
