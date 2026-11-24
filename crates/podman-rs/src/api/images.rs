use hyper::Method;

use crate::{
    ByteStream, Error, Podman, PullStream,
    models::{AuthConfig, LibpodImageSummary, LibpodImagesRemoveReport},
    uri::{Query, image_path},
};

/// Image endpoints. Obtained from [`Podman::images`].
pub struct Images<'a> {
    pub(crate) client: &'a Podman,
}

/// Options for [`Images::pull`].
#[non_exhaustive]
#[derive(Clone, Debug, Default)]
pub struct PullOptions {
    /// Credentials for the registry, sent in the `X-Registry-Auth` header.
    pub auth: Option<AuthConfig>,
    /// Suppress progress output.
    pub quiet: bool,
    /// Pull policy: `always`, `missing`, `never` or `newer`.
    pub policy: Option<String>,
    /// Target CPU architecture, such as `arm64`.
    pub arch: Option<String>,
    /// Target operating system, such as `linux`.
    pub os: Option<String>,
    /// Target CPU variant, such as `v8`.
    pub variant: Option<String>,
    /// Pull every tag of the repository.
    pub all_tags: bool,
    /// Verify TLS certificates of the registry.
    pub tls_verify: Option<bool>,
}

impl PullOptions {
    /// Sets [`PullOptions::auth`].
    pub fn with_auth(mut self, auth: AuthConfig) -> Self {
        self.auth = Some(auth);
        self
    }

    /// Sets [`PullOptions::quiet`].
    pub fn with_quiet(mut self, quiet: bool) -> Self {
        self.quiet = quiet;
        self
    }

    /// Sets [`PullOptions::policy`].
    pub fn with_policy(mut self, policy: impl Into<String>) -> Self {
        self.policy = Some(policy.into());
        self
    }

    /// Sets [`PullOptions::arch`] and [`PullOptions::os`].
    pub fn with_platform(mut self, os: impl Into<String>, arch: impl Into<String>) -> Self {
        self.os = Some(os.into());
        self.arch = Some(arch.into());
        self
    }

    /// Sets [`PullOptions::variant`].
    pub fn with_variant(mut self, variant: impl Into<String>) -> Self {
        self.variant = Some(variant.into());
        self
    }

    /// Sets [`PullOptions::all_tags`].
    pub fn with_all_tags(mut self, all_tags: bool) -> Self {
        self.all_tags = all_tags;
        self
    }

    /// Sets [`PullOptions::tls_verify`].
    pub fn with_tls_verify(mut self, tls_verify: bool) -> Self {
        self.tls_verify = Some(tls_verify);
        self
    }
}

/// Options for [`Images::list`].
#[non_exhaustive]
#[derive(Clone, Debug, Default)]
pub struct ImageListOptions {
    /// Include intermediate images.
    pub all: bool,
}

impl ImageListOptions {
    /// Sets [`ImageListOptions::all`].
    pub fn with_all(mut self, all: bool) -> Self {
        self.all = all;
        self
    }
}

/// Options for [`Images::remove`].
#[non_exhaustive]
#[derive(Clone, Debug, Default)]
pub struct ImageRemoveOptions {
    /// Remove the image even when containers use it.
    pub force: bool,
}

impl ImageRemoveOptions {
    /// Sets [`ImageRemoveOptions::force`].
    pub fn with_force(mut self, force: bool) -> Self {
        self.force = force;
        self
    }
}

impl Images<'_> {
    /// Pulls an image and returns its progress records.
    ///
    /// A failure reported by Podman inside the stream (for example an unknown
    /// image) arrives as an [`Error::Stream`] item.
    pub async fn pull(&self, reference: &str, options: &PullOptions) -> Result<PullStream, Error> {
        let mut query = Query::new();
        query.push("reference", reference);
        query.push_bool("quiet", options.quiet);
        query.push_opt("policy", options.policy.as_deref());
        query.push_opt("Arch", options.arch.as_deref());
        query.push_opt("OS", options.os.as_deref());
        query.push_opt("Variant", options.variant.as_deref());
        query.push_bool("allTags", options.all_tags);
        query.push_bool_opt("tlsVerify", options.tls_verify);

        let mut headers = Vec::new();
        if let Some(auth) = &options.auth {
            let json = serde_json::to_vec(auth)?;
            use base64::Engine;
            let encoded = base64::engine::general_purpose::STANDARD.encode(json);
            headers.push((
                hyper::header::HeaderName::from_static("x-registry-auth"),
                encoded,
            ));
        }
        let response = self
            .client
            .send(
                Method::POST,
                "images/pull",
                &query,
                headers,
                http_body_util::Full::new(bytes::Bytes::new()),
            )
            .await?;
        Ok(PullStream::new(ByteStream::new(response.into_body())))
    }

    /// Lists images.
    pub async fn list(&self, options: &ImageListOptions) -> Result<Vec<LibpodImageSummary>, Error> {
        let mut query = Query::new();
        query.push_bool("all", options.all);
        self.client
            .json(Method::GET, "images/json", &query, None::<&()>)
            .await
    }

    /// Removes an image by name or ID.
    pub async fn remove(
        &self,
        name: &str,
        options: &ImageRemoveOptions,
    ) -> Result<LibpodImagesRemoveReport, Error> {
        let mut query = Query::new();
        query.push_bool("force", options.force);
        self.client
            .json(
                Method::DELETE,
                &format!("images/{}", image_path(name)),
                &query,
                None::<&()>,
            )
            .await
    }
}
