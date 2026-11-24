use hyper::Method;

use crate::{
    Error, Podman,
    models::{AuthConfig, LibpodImageSummary, LibpodImagesRemoveReport},
    uri::{Query, segment},
};

pub struct Images<'a> {
    pub(crate) client: &'a Podman,
}

#[derive(Clone, Debug, Default)]
pub struct PullOptions {
    /// Credentials sent in the `X-Registry-Auth` header.
    pub auth: Option<AuthConfig>,
    pub quiet: bool,
    pub policy: Option<String>,
    pub arch: Option<String>,
    pub os: Option<String>,
    pub variant: Option<String>,
    pub all_tags: bool,
    pub tls_verify: Option<bool>,
}

impl Images<'_> {
    /// Pulls an image and returns its progress records.
    pub async fn pull(
        &self,
        reference: &str,
        options: &PullOptions,
    ) -> Result<crate::PullStream, Error> {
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
        Ok(crate::PullStream::new(crate::ByteStream::new(
            response.into_body(),
        )))
    }

    pub async fn list(&self, all: bool) -> Result<Vec<LibpodImageSummary>, Error> {
        let mut query = Query::new();
        query.push_bool("all", all);
        self.client
            .json(Method::GET, "images/json", &query, None::<&()>)
            .await
    }

    pub async fn remove(&self, name: &str, force: bool) -> Result<LibpodImagesRemoveReport, Error> {
        let mut query = Query::new();
        query.push_bool("force", force);
        self.client
            .json(
                Method::DELETE,
                &format!("images/{}", segment(name)),
                &query,
                None::<&()>,
            )
            .await
    }
}
