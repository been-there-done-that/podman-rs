#[cfg(test)]
mod tests {
    use crate::models::{
        AuthConfig, ErrorModel, IdMap, IdMappingOptions, LibpodImagesPullReport, Namespace,
        NamespaceMode, SpecGenerator,
    };

    #[test]
    fn create_spec_round_trip_includes_idmappings_and_userns() {
        let spec = SpecGenerator {
            image: Some("docker.io/library/alpine:latest".to_owned()),
            idmappings: Some(IdMappingOptions {
                uid_map: vec![IdMap {
                    container_id: Some(0),
                    host_id: Some(1000000000),
                    size: Some(65536),
                }],
                ..Default::default()
            }),
            userns: Some(Namespace {
                nsmode: Some(NamespaceMode("private".to_owned())),
                value: None,
            }),
            ..Default::default()
        };
        let json = serde_json::to_string(&spec).unwrap();
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["idmappings"]["UIDMap"][0]["container_id"], 0);
        assert_eq!(value["idmappings"]["UIDMap"][0]["host_id"], 1000000000);
        assert_eq!(value["userns"]["nsmode"], "private");
        let decoded: SpecGenerator = serde_json::from_str(&json).unwrap();
        let mappings = decoded.idmappings.unwrap().uid_map;
        assert_eq!(mappings[0].size, Some(65536));
        assert_eq!(decoded.userns.unwrap().nsmode.unwrap().0, "private");
    }

    #[test]
    fn error_models_round_trip() {
        let error = ErrorModel {
            cause: Some("bad reference".to_owned()),
            message: Some("no such image".to_owned()),
            response: Some(404),
        };
        let json = serde_json::to_string(&error).unwrap();
        assert_eq!(
            json,
            r#"{"cause":"bad reference","message":"no such image","response":404}"#
        );
        let decoded: ErrorModel = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded.response, Some(404));
    }

    #[test]
    fn pull_report_round_trip() {
        let report = LibpodImagesPullReport {
            error: None,
            id: Some("abc".to_owned()),
            images: vec!["abc".to_owned()],
            stream: Some("pulling\n".to_owned()),
        };
        let json = serde_json::to_string(&report).unwrap();
        let decoded: LibpodImagesPullReport = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded.id, report.id);
        assert_eq!(decoded.stream, report.stream);
    }

    #[test]
    fn debug_output_does_not_print_registry_secrets() {
        let auth = AuthConfig {
            username: Some("robot".to_owned()),
            password: Some("hunter2-secret".to_owned()),
            identitytoken: Some("token-secret".to_owned()),
            ..Default::default()
        };
        let debug = format!("{auth:?}");
        assert!(debug.contains("robot"), "{debug}");
        assert!(!debug.contains("hunter2-secret"), "{debug}");
        assert!(!debug.contains("token-secret"), "{debug}");
        assert!(debug.contains("<redacted>"), "{debug}");

        let options = crate::PullOptions::default()
            .with_auth(auth)
            .with_policy("missing");
        let debug = format!("{options:?}");
        assert!(!debug.contains("hunter2-secret"), "{debug}");
        assert!(debug.contains("missing"), "{debug}");
    }

    #[test]
    fn namespace_mode_constructors() {
        assert_eq!(NamespaceMode::auto().as_str(), "auto");
        assert_eq!(NamespaceMode::host().as_str(), "host");
        assert_eq!(NamespaceMode::private().as_str(), "private");
        assert_eq!(NamespaceMode::keep_id().as_str(), "keep-id");
        assert_eq!(NamespaceMode::container("db").as_str(), "container:db");
        let parsed: NamespaceMode = "host".parse().unwrap();
        assert_eq!(parsed, NamespaceMode::host());
    }

    #[test]
    fn auth_config_round_trip() {
        let auth = AuthConfig {
            username: Some("user".to_owned()),
            password: Some("secret".to_owned()),
            serveraddress: Some("quay.io".to_owned()),
            ..Default::default()
        };
        let json = serde_json::to_string(&auth).unwrap();
        let decoded: AuthConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded.password, auth.password);
    }
}
