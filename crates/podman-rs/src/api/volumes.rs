use hyper::Method;

use crate::{
    Error, Podman,
    models::{VolumeConfigResponse, VolumeCreateOptions},
    uri::{Query, segment},
};

pub struct Volumes<'a> {
    pub(crate) client: &'a Podman,
}

impl Volumes<'_> {
    pub async fn create(
        &self,
        options: &VolumeCreateOptions,
    ) -> Result<VolumeConfigResponse, Error> {
        self.client
            .json(Method::POST, "volumes/create", &Query::new(), Some(options))
            .await
    }

    pub async fn list(&self) -> Result<Vec<VolumeConfigResponse>, Error> {
        self.client
            .json(Method::GET, "volumes/json", &Query::new(), None::<&()>)
            .await
    }

    pub async fn inspect(&self, name: &str) -> Result<VolumeConfigResponse, Error> {
        self.client
            .json(
                Method::GET,
                &format!("volumes/{}/json", segment(name)),
                &Query::new(),
                None::<&()>,
            )
            .await
    }

    pub async fn remove(&self, name: &str, force: bool) -> Result<(), Error> {
        let mut query = Query::new();
        query.push_bool("force", force);
        self.client
            .empty(
                Method::DELETE,
                &format!("volumes/{}", segment(name)),
                &query,
            )
            .await
    }
}
