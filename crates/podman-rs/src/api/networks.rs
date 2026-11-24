use hyper::Method;

use crate::{
    Error, Podman,
    models::{Network, NetworkCreateLibpod, NetworkInspectReport, NetworkRmReport},
    uri::{Query, segment},
};

pub struct Networks<'a> {
    pub(crate) client: &'a Podman,
}

impl Networks<'_> {
    pub async fn create(&self, options: &NetworkCreateLibpod) -> Result<Network, Error> {
        self.client
            .json(
                Method::POST,
                "networks/create",
                &Query::new(),
                Some(options),
            )
            .await
    }

    pub async fn list(&self) -> Result<Vec<Network>, Error> {
        self.client
            .json(Method::GET, "networks/json", &Query::new(), None::<&()>)
            .await
    }

    pub async fn inspect(&self, name: &str) -> Result<NetworkInspectReport, Error> {
        self.client
            .json(
                Method::GET,
                &format!("networks/{}/json", segment(name)),
                &Query::new(),
                None::<&()>,
            )
            .await
    }

    pub async fn remove(&self, name: &str, force: bool) -> Result<Vec<NetworkRmReport>, Error> {
        let mut query = Query::new();
        query.push_bool("force", force);
        self.client
            .json(
                Method::DELETE,
                &format!("networks/{}", segment(name)),
                &query,
                None::<&()>,
            )
            .await
    }
}
