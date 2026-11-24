use hyper::Method;

use crate::{
    Error, Podman,
    models::{VolumeConfigResponse, VolumeCreateOptions},
    uri::{Query, segment},
};

/// Volume endpoints. Obtained from [`Podman::volumes`].
pub struct Volumes<'a> {
    pub(crate) client: &'a Podman,
}

/// Options for [`Volumes::remove`].
#[non_exhaustive]
#[derive(Clone, Debug, Default)]
pub struct VolumeRemoveOptions {
    /// Remove the volume even when containers use it.
    pub force: bool,
}

impl VolumeRemoveOptions {
    /// Sets [`VolumeRemoveOptions::force`].
    pub fn with_force(mut self, force: bool) -> Self {
        self.force = force;
        self
    }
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

    pub async fn remove(&self, name: &str, options: &VolumeRemoveOptions) -> Result<(), Error> {
        let mut query = Query::new();
        query.push_bool("force", options.force);
        self.client
            .empty(
                Method::DELETE,
                &format!("volumes/{}", segment(name)),
                &query,
            )
            .await
    }
}
