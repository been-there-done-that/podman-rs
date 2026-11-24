use std::fmt::Display;

use percent_encoding::{AsciiSet, CONTROLS, utf8_percent_encode};

/// Characters escaped inside one path segment or one query value: controls,
/// spaces and every reserved or delimiting character. Used for names that
/// must stay in a single component.
const COMPONENT_ENCODE_SET: &AsciiSet = &CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'#')
    .add(b'%')
    .add(b'&')
    .add(b'\'')
    .add(b'(')
    .add(b')')
    .add(b'*')
    .add(b'+')
    .add(b',')
    .add(b'/')
    .add(b':')
    .add(b';')
    .add(b'<')
    .add(b'=')
    .add(b'>')
    .add(b'?')
    .add(b'@')
    .add(b'[')
    .add(b'\\')
    .add(b']')
    .add(b'^')
    .add(b'`')
    .add(b'{')
    .add(b'|')
    .add(b'}');

/// Encodes a single path component so names with spaces or slashes stay in one
/// component.
pub(crate) fn segment(value: &str) -> String {
    utf8_percent_encode(value, COMPONENT_ENCODE_SET).to_string()
}

/// Image names contain `/` (repository paths) and `:` (tags or digests). The
/// Podman router matches image names with a greedy `{name:.*}` pattern, so
/// those two characters are sent unencoded.
const IMAGE_ENCODE_SET: &AsciiSet = &COMPONENT_ENCODE_SET.remove(b'/').remove(b':');

/// Encodes an image name for use in a request path.
pub(crate) fn image_path(name: &str) -> String {
    utf8_percent_encode(name, IMAGE_ENCODE_SET).to_string()
}

#[derive(Debug, Default)]
pub(crate) struct Query(Vec<(String, String)>);

impl Query {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn push(&mut self, key: &str, value: impl Display) -> &mut Self {
        self.0.push((key.to_owned(), value.to_string()));
        self
    }

    pub(crate) fn push_opt<T: Display>(&mut self, key: &str, value: Option<T>) -> &mut Self {
        if let Some(value) = value {
            self.push(key, value);
        }
        self
    }

    pub(crate) fn push_bool(&mut self, key: &str, value: bool) -> &mut Self {
        self.push(key, value)
    }

    pub(crate) fn push_bool_opt(&mut self, key: &str, value: Option<bool>) -> &mut Self {
        if let Some(value) = value {
            self.push_bool(key, value);
        }
        self
    }

    pub(crate) fn encode(&self) -> String {
        let mut result = String::new();
        for (index, (key, value)) in self.0.iter().enumerate() {
            if index > 0 {
                result.push('&');
            }
            result.push_str(key);
            result.push('=');
            result.push_str(&utf8_percent_encode(value, COMPONENT_ENCODE_SET).to_string());
        }
        result
    }
}

pub(crate) fn uri(api_version: &str, path: &str, query: &Query) -> String {
    let path = path.trim_start_matches('/');
    let mut result = format!("/{}/libpod/{path}", api_version.trim_matches('/'));
    let encoded = query.encode();
    if !encoded.is_empty() {
        result.push('?');
        result.push_str(&encoded);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_query_values() {
        let mut query = Query::new();
        query.push("reference", "docker.io/library/alpine:latest");
        query.push("filters", "name=prs a/b");
        assert_eq!(
            query.encode(),
            "reference=docker.io%2Flibrary%2Falpine%3Alatest&filters=name%3Dprs%20a%2Fb"
        );
    }

    #[test]
    fn builds_versioned_paths() {
        assert_eq!(
            uri("v5.0.0", "/containers/prs%20one/start", &Query::new()),
            "/v5.0.0/libpod/containers/prs%20one/start"
        );
    }

    #[test]
    fn omits_empty_query() {
        assert_eq!(
            uri("v5.0.0", "_ping", &Query::new()),
            "/v5.0.0/libpod/_ping"
        );
    }

    #[test]
    fn image_names_keep_their_slashes_and_tags() {
        assert_eq!(
            image_path("docker.io/library/alpine:latest"),
            "docker.io/library/alpine:latest"
        );
        assert_eq!(image_path("sha256:abcdef"), "sha256:abcdef");
        assert_eq!(image_path("my image/x?y#z"), "my%20image/x%3Fy%23z");
    }

    #[test]
    fn segments_encode_slashes() {
        assert_eq!(segment("a/b:c"), "a%2Fb%3Ac");
    }

    #[test]
    fn omits_absent_optional_values() {
        let mut query = Query::new();
        query.push_opt("limit", None::<u32>);
        query.push_bool("all", true);
        query.push_bool_opt("force", None);
        assert_eq!(query.encode(), "all=true");
    }
}
