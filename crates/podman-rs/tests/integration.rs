use std::path::{Path, PathBuf};
use std::process::Command;

use futures_util::StreamExt;
use podman_rs::{
    CheckpointOptions, ListOptions, LogSource, LogsOptions, Podman, RestoreOptions,
    models::{IdMap, IdMappingOptions, Namespace, NamespaceMode, SpecGenerator},
};

fn client() -> Option<Podman> {
    match std::env::var("PODMAN_SOCKET") {
        Ok(socket) => Some(Podman::unix(socket)),
        Err(_) => {
            eprintln!("skipping integration test: PODMAN_SOCKET is not set");
            None
        }
    }
}

fn name(label: &str) -> String {
    format!("prs-it-{label}-{}", std::process::id())
}

struct Cleanup {
    socket: String,
    containers: Vec<String>,
    volumes: Vec<String>,
    networks: Vec<String>,
    files: Vec<PathBuf>,
}

impl Cleanup {
    fn new(socket: &str) -> Self {
        Self {
            socket: socket.to_owned(),
            containers: Vec::new(),
            volumes: Vec::new(),
            networks: Vec::new(),
            files: Vec::new(),
        }
    }

    fn container(&mut self, name: impl Into<String>) {
        self.containers.push(name.into());
    }

    fn volume(&mut self, name: impl Into<String>) {
        self.volumes.push(name.into());
    }

    fn network(&mut self, name: impl Into<String>) {
        self.networks.push(name.into());
    }

    fn file(&mut self, path: impl AsRef<Path>) {
        self.files.push(path.as_ref().to_owned());
    }
}

impl Drop for Cleanup {
    fn drop(&mut self) {
        for container in &self.containers {
            let _ = Command::new("podman")
                .arg("--url")
                .arg(format!("unix://{}", self.socket))
                .args(["rm", "-f", container])
                .output();
        }
        for volume in &self.volumes {
            let _ = Command::new("podman")
                .arg("--url")
                .arg(format!("unix://{}", self.socket))
                .args(["volume", "rm", "-f", volume])
                .output();
        }
        for network in &self.networks {
            let _ = Command::new("podman")
                .arg("--url")
                .arg(format!("unix://{}", self.socket))
                .args(["network", "rm", "-f", network])
                .output();
        }
        for path in &self.files {
            let _ = std::fs::remove_file(path);
        }
    }
}

fn running_spec(name: &str, runtime: &str) -> SpecGenerator {
    SpecGenerator {
        name: Some(name.to_owned()),
        image: Some("docker.io/library/alpine:latest".to_owned()),
        command: vec!["sleep".to_owned(), "1000".to_owned()],
        oci_runtime: Some(runtime.to_owned()),
        ..Default::default()
    }
}

#[tokio::test]
async fn system_ping_version_and_info() {
    let Some(client) = client() else { return };
    assert_eq!(client.system().ping().await.unwrap(), "OK");
    let version = client.system().version().await.unwrap();
    assert!(
        version
            .components
            .iter()
            .any(|component| component.name.as_deref() == Some("Podman Engine"))
    );
    let info = client.system().info().await.unwrap();
    assert!(info.host.is_some());
}

#[tokio::test]
async fn pull_alpine() {
    let Some(client) = client() else { return };
    let options = podman_rs::PullOptions::default().with_policy("missing");
    let records: Vec<_> = client
        .images()
        .pull("docker.io/library/alpine:latest", &options)
        .await
        .unwrap()
        .collect()
        .await;
    let records: Vec<_> = records.into_iter().collect::<Result<_, _>>().unwrap();
    assert!(
        records
            .iter()
            .any(|record| record.id.is_some() || !record.images.is_empty())
    );
    let images = client
        .images()
        .list(&podman_rs::ImageListOptions::default().with_all(true))
        .await
        .unwrap();
    assert!(
        images
            .iter()
            .any(|image| image.repo_tags.iter().any(|tag| tag.contains("alpine")))
    );
}

#[tokio::test]
async fn container_lifecycle() {
    let Some(client) = client() else { return };
    let socket = client.socket().to_string_lossy().into_owned();
    let mut cleanup = Cleanup::new(&socket);
    let container = name("lifecycle");
    cleanup.container(&container);

    let spec = SpecGenerator {
        name: Some(container.clone()),
        image: Some("docker.io/library/alpine:latest".to_owned()),
        command: vec![
            "sh".to_owned(),
            "-c".to_owned(),
            "echo prs-hello; sleep 1000".to_owned(),
        ],
        ..Default::default()
    };
    let created = client.containers().create(&spec).await.unwrap();
    assert!(!created.id.is_empty());
    client.containers().start(&container).await.unwrap();

    let inspected = client.containers().inspect(&container).await.unwrap();
    assert_eq!(inspected.state.as_ref().unwrap().running, Some(true));
    let listed = client
        .containers()
        .list(&ListOptions::default())
        .await
        .unwrap();
    assert!(
        listed
            .iter()
            .any(|item| item.names.iter().any(|n| n.contains(&container)))
    );

    let logs: Vec<_> = client
        .containers()
        .logs(&container, &LogsOptions::default())
        .await
        .unwrap()
        .collect()
        .await;
    let logs: Vec<_> = logs.into_iter().collect::<Result<_, _>>().unwrap();
    let text: String = logs
        .iter()
        .filter(|entry| entry.source == LogSource::Stdout)
        .map(|entry| String::from_utf8_lossy(&entry.data).into_owned())
        .collect();
    assert!(text.contains("prs-hello"), "logs were {text:?}");

    client.containers().stop(&container, Some(1)).await.unwrap();
    let code = client.containers().wait(&container).await.unwrap();
    assert!(code != 0);
    let removed = client
        .containers()
        .remove(&container, &Default::default())
        .await
        .unwrap();
    assert_eq!(removed.len(), 1);
    assert_eq!(removed[0].id.as_deref(), Some(created.id.as_str()));
}

#[tokio::test]
async fn explicit_uid_mapping() {
    let Some(client) = client() else { return };
    let socket = client.socket().to_string_lossy().into_owned();
    let mut cleanup = Cleanup::new(&socket);
    let container = name("uidmap");
    cleanup.container(&container);

    let mapping = IdMap {
        container_id: Some(0),
        host_id: Some(1000000000),
        size: Some(65536),
    };
    let spec = SpecGenerator {
        userns: Some(Namespace {
            nsmode: Some(NamespaceMode("private".to_owned())),
            value: None,
        }),
        idmappings: Some(IdMappingOptions {
            uid_map: vec![mapping.clone()],
            gid_map: vec![mapping],
            ..Default::default()
        }),
        ..running_spec(&container, "runc")
    };
    client.containers().create(&spec).await.unwrap();
    client.containers().start(&container).await.unwrap();

    let inspected = client.containers().inspect(&container).await.unwrap();
    let pid = inspected.state.as_ref().unwrap().pid.unwrap();
    assert!(pid > 0);
    let status = tokio::fs::read_to_string(format!("/proc/{pid}/status"))
        .await
        .unwrap();
    let uid_line = status
        .lines()
        .find(|line| line.starts_with("Uid:"))
        .unwrap();
    let host_uid: u32 = uid_line.split_whitespace().nth(1).unwrap().parse().unwrap();
    assert_eq!(host_uid, 1000000000, "process status: {uid_line}");
    let gid_line = status
        .lines()
        .find(|line| line.starts_with("Gid:"))
        .unwrap();
    let host_gid: u32 = gid_line.split_whitespace().nth(1).unwrap().parse().unwrap();
    assert_eq!(host_gid, 1000000000, "process status: {gid_line}");
}

#[tokio::test]
async fn checkpoint_and_restore_in_place() {
    let Some(client) = client() else { return };
    let socket = client.socket().to_string_lossy().into_owned();
    let mut cleanup = Cleanup::new(&socket);
    let container = name("checkpoint");
    cleanup.container(&container);

    client
        .containers()
        .create(&running_spec(&container, "runc"))
        .await
        .unwrap();
    client.containers().start(&container).await.unwrap();
    let check = client
        .containers()
        .checkpoint(&container, &CheckpointOptions::default())
        .await
        .unwrap();
    assert!(!check.id.is_empty());
    let restored = client
        .containers()
        .restore(&container, &RestoreOptions::default())
        .await
        .unwrap();
    assert_eq!(restored.id, check.id);
    let inspected = client.containers().inspect(&container).await.unwrap();
    assert_eq!(inspected.id.as_deref(), Some(check.id.as_str()));
}

#[tokio::test]
async fn checkpoint_export_and_import() {
    let Some(client) = client() else { return };
    let socket = client.socket().to_string_lossy().into_owned();
    let mut cleanup = Cleanup::new(&socket);
    let container = name("export");
    cleanup.container(&container);

    let created = client
        .containers()
        .create(&running_spec(&container, "runc"))
        .await
        .unwrap();
    client.containers().start(&container).await.unwrap();
    let archive = std::env::temp_dir().join(format!("prs-it-{}.tar.gz", std::process::id()));
    cleanup.file(&archive);
    client
        .containers()
        .checkpoint_export_to_file(&container, &CheckpointOptions::default(), &archive)
        .await
        .unwrap();
    assert!(tokio::fs::metadata(&archive).await.unwrap().len() > 0);

    client
        .containers()
        .remove(
            &container,
            &podman_rs::RemoveOptions::default().with_force(true),
        )
        .await
        .unwrap();

    let imported_name = name("import");
    cleanup.container(&imported_name);
    let restored = client
        .containers()
        .restore_import_from_file(&imported_name, &RestoreOptions::default(), &archive)
        .await
        .unwrap();
    assert_eq!(restored.id, created.id);
    let inspected = client.containers().inspect(&restored.id).await.unwrap();
    assert_eq!(inspected.id.as_deref(), Some(created.id.as_str()));
}

#[tokio::test]
async fn stats_kill_and_storage_apis() {
    let Some(client) = client() else { return };
    let socket = client.socket().to_string_lossy().into_owned();
    let mut cleanup = Cleanup::new(&socket);
    let container = name("stats");
    cleanup.container(&container);

    client
        .containers()
        .create(&running_spec(&container, "runc"))
        .await
        .unwrap();
    client.containers().start(&container).await.unwrap();
    let sample = client
        .containers()
        .stats(&container)
        .await
        .unwrap()
        .next()
        .await
        .unwrap()
        .unwrap();
    assert!(sample.container_id.is_some() || sample.name.is_some());
    client
        .containers()
        .kill(&container, Some("SIGTERM"))
        .await
        .unwrap();

    let volume = name("volume");
    cleanup.volume(&volume);
    let created = client
        .volumes()
        .create(&podman_rs::models::VolumeCreateOptions {
            name: Some(volume.clone()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(created.name.as_deref(), Some(volume.as_str()));
    assert!(
        client
            .volumes()
            .list()
            .await
            .unwrap()
            .iter()
            .any(|item| item.name.as_deref() == Some(volume.as_str()))
    );
    client.volumes().inspect(&volume).await.unwrap();
    client
        .volumes()
        .remove(&volume, &podman_rs::VolumeRemoveOptions::default())
        .await
        .unwrap();

    let network = name("network");
    cleanup.network(&network);
    let created = client
        .networks()
        .create(&podman_rs::models::NetworkCreateLibpod {
            name: Some(network.clone()),
            driver: Some("bridge".to_owned()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(created.name.as_deref(), Some(network.as_str()));
    assert!(
        client
            .networks()
            .list()
            .await
            .unwrap()
            .iter()
            .any(|item| item.name.as_deref() == Some(network.as_str()))
    );
    client.networks().inspect(&network).await.unwrap();
    client
        .networks()
        .remove(&network, &podman_rs::NetworkRemoveOptions::default())
        .await
        .unwrap();
}

#[tokio::test]
async fn checkpoint_export_import_bytes() {
    let Some(client) = client() else { return };
    let socket = client.socket().to_string_lossy().into_owned();
    let mut cleanup = Cleanup::new(&socket);
    let container = name("export-bytes");
    cleanup.container(&container);

    let created = client
        .containers()
        .create(&running_spec(&container, "runc"))
        .await
        .unwrap();
    client.containers().start(&container).await.unwrap();
    let archive = client
        .containers()
        .checkpoint_export(&container, &CheckpointOptions::default())
        .await
        .unwrap()
        .to_bytes()
        .await
        .unwrap();
    assert!(!archive.is_empty());
    client
        .containers()
        .remove(
            &container,
            &podman_rs::RemoveOptions::default().with_force(true),
        )
        .await
        .unwrap();

    let imported_name = name("import-bytes");
    cleanup.container(&imported_name);
    let stream = futures_util::stream::iter(vec![Ok::<bytes::Bytes, std::io::Error>(archive)]);
    let restored = client
        .containers()
        .restore_import(&imported_name, &RestoreOptions::default(), stream)
        .await
        .unwrap();
    assert_eq!(restored.id, created.id);
}
