//! Integration tests against a running Podman service.
//!
//! The tests run only when `PODMAN_SOCKET` is set to the socket path. The
//! checkpoint and UID-mapping tests also need a root service, and checkpoint
//! tests need `criu` on `PATH`; they are skipped otherwise.
//!
//! Every resource is named `prs-it-<test>-<pid>`. Cleanup removes only those
//! names, through this crate's own API, and logs any error it cannot handle.

use std::path::{Path, PathBuf};
use std::time::Duration;

use bytes::Bytes;
use futures_util::StreamExt;
use podman_rs::{
    CheckpointOptions, ImageListOptions, ListOptions, LogEntry, LogSource, LogsOptions,
    NetworkRemoveOptions, Podman, PullOptions, RemoveOptions, RestoreOptions, StateChange,
    VolumeRemoveOptions,
    models::{
        IdMap, IdMappingOptions, Namespace, NamespaceMode, NetworkCreateLibpod, SpecGenerator,
        VolumeCreateOptions,
    },
};

const IMAGE: &str = "docker.io/library/alpine:latest";

/// Prints a numbered line every 0.2 seconds, so a restored process can be told
/// apart from a restarted one: the numbers continue after a restore.
const TICKER: &str = r#"i=0; while true; do i=$((i+1)); echo "tick $i"; sleep 0.2; done"#;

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

fn sh(script: &str) -> Vec<String> {
    vec!["sh".to_owned(), "-c".to_owned(), script.to_owned()]
}

fn is_root() -> bool {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| {
            status
                .lines()
                .find(|line| line.starts_with("Uid:"))
                .map(|line| line.split_whitespace().nth(1) == Some("0"))
        })
        .unwrap_or(false)
}

fn criu_on_path() -> bool {
    std::env::var_os("PATH").is_some_and(|paths| {
        std::env::split_paths(&paths).any(|directory| directory.join("criu").is_file())
    })
}

/// Returns `false` and says why when checkpoint tests cannot run here.
fn checkpoint_supported() -> bool {
    if !is_root() {
        eprintln!("skipping checkpoint test: needs a root Podman service");
        return false;
    }
    if !criu_on_path() {
        eprintln!("skipping checkpoint test: criu is not on PATH");
        return false;
    }
    true
}

fn is_not_found(error: &podman_rs::Error) -> bool {
    error.status() == Some(404)
}

/// Resources created by one test. Dropping it removes them with the crate's
/// own client. The removal runs on its own thread, because a drop cannot
/// await inside the test's runtime.
struct Cleanup {
    client: Podman,
    containers: Vec<String>,
    volumes: Vec<String>,
    networks: Vec<String>,
    files: Vec<PathBuf>,
}

impl Cleanup {
    fn new(client: &Podman) -> Self {
        Self {
            client: client.clone(),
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
        let client = self.client.clone();
        let containers = std::mem::take(&mut self.containers);
        let volumes = std::mem::take(&mut self.volumes);
        let networks = std::mem::take(&mut self.networks);
        let files = std::mem::take(&mut self.files);
        let worker = std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("cleanup runtime");
            runtime.block_on(async move {
                for container in containers {
                    let options = RemoveOptions::default().with_force(true);
                    match client.containers().remove(&container, &options).await {
                        Ok(_) => {}
                        Err(error) if is_not_found(&error) => {}
                        Err(error) => eprintln!("cleanup: container {container}: {error}"),
                    }
                }
                for volume in volumes {
                    let options = VolumeRemoveOptions::default().with_force(true);
                    match client.volumes().remove(&volume, &options).await {
                        Ok(()) => {}
                        Err(error) if is_not_found(&error) => {}
                        Err(error) => eprintln!("cleanup: volume {volume}: {error}"),
                    }
                }
                for network in networks {
                    let options = NetworkRemoveOptions::default().with_force(true);
                    match client.networks().remove(&network, &options).await {
                        Ok(_) => {}
                        Err(error) if is_not_found(&error) => {}
                        Err(error) => eprintln!("cleanup: network {network}: {error}"),
                    }
                }
            });
            for file in files {
                match std::fs::remove_file(&file) {
                    Ok(()) => {}
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                    Err(error) => eprintln!("cleanup: file {}: {error}", file.display()),
                }
            }
        });
        if worker.join().is_err() {
            eprintln!("cleanup thread panicked");
        }
    }
}

fn spec(name: &str, command: Vec<String>) -> SpecGenerator {
    SpecGenerator {
        name: Some(name.to_owned()),
        image: Some(IMAGE.to_owned()),
        command,
        ..Default::default()
    }
}

/// Only the stdout text of a container's logs, as lossy UTF-8.
async fn stdout_text(client: &Podman, container: &str) -> String {
    let entries: Vec<LogEntry> = client
        .containers()
        .logs(container, &LogsOptions::default())
        .await
        .unwrap()
        .collect::<Vec<_>>()
        .await
        .into_iter()
        .collect::<Result<_, _>>()
        .unwrap();
    entries
        .iter()
        .filter(|entry| entry.source == LogSource::Stdout)
        .map(|entry| String::from_utf8_lossy(&entry.data).into_owned())
        .collect()
}

/// Polls the logs until `needle` appears, or fails after about ten seconds.
async fn wait_for_output(client: &Podman, container: &str, needle: &str) -> String {
    for _ in 0..40 {
        let text = stdout_text(client, container).await;
        if text.contains(needle) {
            return text;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    panic!("container {container} never printed {needle:?}");
}

/// The highest `tick N` number in the logs, once at least `at_least` is seen.
async fn wait_for_ticks(client: &Podman, container: &str, at_least: u64) -> u64 {
    for _ in 0..60 {
        let highest = max_tick(&stdout_text(client, container).await);
        if highest >= at_least {
            return highest;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    panic!("container {container} did not reach tick {at_least}");
}

fn max_tick(text: &str) -> u64 {
    text.lines()
        .filter_map(|line| line.strip_prefix("tick "))
        .filter_map(|number| number.trim().parse::<u64>().ok())
        .max()
        .unwrap_or(0)
}

/// Streams a file in 64 KiB chunks, so the upload never holds the whole file.
fn file_chunks(path: PathBuf) -> impl futures_core::Stream<Item = Result<Bytes, std::io::Error>> {
    futures_util::stream::unfold(None, move |state| {
        let path = path.clone();
        async move {
            use tokio::io::AsyncReadExt;
            let mut file = match state {
                Some(file) => file,
                None => match tokio::fs::File::open(&path).await {
                    Ok(file) => file,
                    Err(error) => return Some((Err(error), None)),
                },
            };
            let mut buffer = vec![0u8; 64 * 1024];
            match file.read(&mut buffer).await {
                Ok(0) => None,
                Ok(read) => {
                    buffer.truncate(read);
                    Some((Ok(Bytes::from(buffer)), Some(file)))
                }
                Err(error) => Some((Err(error), None)),
            }
        }
    })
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
async fn pull_alpine_and_list_it() {
    let Some(client) = client() else { return };
    let options = PullOptions::default().with_policy("missing");
    let records: Vec<_> = client
        .images()
        .pull(IMAGE, &options)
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
        .list(&ImageListOptions::default().with_all(true))
        .await
        .unwrap();
    assert!(
        images
            .iter()
            .any(|image| image.repo_tags.iter().any(|tag| tag.contains("alpine")))
    );
}

#[tokio::test]
async fn pulling_a_missing_image_fails() {
    let Some(client) = client() else { return };
    let reference = "docker.io/library/prs-it-no-such-image:does-not-exist";
    match client
        .images()
        .pull(reference, &PullOptions::default())
        .await
    {
        // The service rejected the request outright.
        Err(_) => {}
        // The failure arrived inside the stream.
        Ok(stream) => {
            let items: Vec<_> = stream.collect().await;
            assert!(
                items.iter().any(|item| item.is_err()),
                "pulling {reference} succeeded: {items:?}"
            );
        }
    }
}

#[tokio::test]
async fn container_lifecycle() {
    let Some(client) = client() else { return };
    let mut cleanup = Cleanup::new(&client);
    let container = name("lifecycle");
    cleanup.container(&container);

    let created = client
        .containers()
        .create(&spec(&container, sh("echo prs-hello; sleep 1000")))
        .await
        .unwrap();
    assert!(!created.id.is_empty());
    assert_eq!(
        client.containers().start(&container).await.unwrap(),
        StateChange::Changed
    );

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

    let text = wait_for_output(&client, &container, "prs-hello").await;
    assert!(text.contains("prs-hello"), "logs were {text:?}");

    assert_eq!(
        client.containers().stop(&container, Some(1)).await.unwrap(),
        StateChange::Changed
    );
    // The shell is PID 1 and ignores SIGTERM, so the stop escalates to SIGKILL
    // after the one-second timeout. That exit status is 128 + 9.
    let code = client.containers().wait(&container).await.unwrap();
    assert_eq!(code, 137, "exit code after timed-out stop");

    let removed = client
        .containers()
        .remove(&container, &RemoveOptions::default())
        .await
        .unwrap();
    assert_eq!(removed.len(), 1);
    assert_eq!(removed[0].id.as_deref(), Some(created.id.as_str()));
}

#[tokio::test]
async fn start_and_stop_report_unchanged_state() {
    let Some(client) = client() else { return };
    let mut cleanup = Cleanup::new(&client);
    let container = name("state");
    cleanup.container(&container);

    client
        .containers()
        .create(&spec(&container, sh("sleep 1000")))
        .await
        .unwrap();
    assert_eq!(
        client.containers().start(&container).await.unwrap(),
        StateChange::Changed
    );
    // Podman answers 304 when the container is already running.
    assert_eq!(
        client.containers().start(&container).await.unwrap(),
        StateChange::Unchanged
    );
    assert_eq!(
        client.containers().stop(&container, Some(0)).await.unwrap(),
        StateChange::Changed
    );
    // And 304 again when it is already stopped.
    assert_eq!(
        client.containers().stop(&container, Some(0)).await.unwrap(),
        StateChange::Unchanged
    );
}

#[tokio::test]
async fn logs_of_a_tty_container_are_raw_output() {
    let Some(client) = client() else { return };
    let mut cleanup = Cleanup::new(&client);
    let container = name("tty");
    cleanup.container(&container);

    let mut tty_spec = spec(&container, sh("echo prs-tty-line; sleep 1000"));
    tty_spec.terminal = Some(true);
    client.containers().create(&tty_spec).await.unwrap();
    client.containers().start(&container).await.unwrap();

    // The libpod endpoint frames output even for a TTY container, so the
    // default read must give clean records with no header bytes.
    let text = wait_for_output(&client, &container, "prs-tty-line").await;
    assert_eq!(text, "prs-tty-line\r\n", "TTY log text");

    let entries: Vec<LogEntry> = client
        .containers()
        .logs(&container, &LogsOptions::default())
        .await
        .unwrap()
        .collect::<Vec<_>>()
        .await
        .into_iter()
        .collect::<Result<_, _>>()
        .unwrap();
    assert!(!entries.is_empty());
    assert!(
        entries
            .iter()
            .all(|entry| entry.source == LogSource::Stdout),
        "unexpected stream in TTY logs: {entries:?}"
    );
    let joined: Vec<u8> = entries
        .iter()
        .flat_map(|entry| entry.data.to_vec())
        .collect();
    assert_eq!(joined, b"prs-tty-line\r\n");
}

#[tokio::test]
async fn explicit_uid_mapping() {
    let Some(client) = client() else { return };
    if !is_root() {
        eprintln!("skipping UID mapping test: needs a root Podman service");
        return;
    }
    let mut cleanup = Cleanup::new(&client);
    let container = name("uidmap");
    cleanup.container(&container);

    let mapping = IdMap {
        container_id: Some(0),
        host_id: Some(1000000000),
        size: Some(65536),
    };
    let mut mapped = spec(&container, sh("sleep 1000"));
    mapped.oci_runtime = Some("runc".to_owned());
    mapped.userns = Some(Namespace {
        nsmode: Some(NamespaceMode::private()),
        value: None,
    });
    mapped.idmappings = Some(IdMappingOptions {
        uid_map: vec![mapping.clone()],
        gid_map: vec![mapping],
        ..Default::default()
    });
    client.containers().create(&mapped).await.unwrap();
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
async fn checkpoint_and_restore_in_place_keeps_state() {
    let Some(client) = client() else { return };
    if !checkpoint_supported() {
        return;
    }
    let mut cleanup = Cleanup::new(&client);
    let container = name("checkpoint");
    cleanup.container(&container);

    let mut ticker = spec(&container, sh(TICKER));
    ticker.oci_runtime = Some("runc".to_owned());
    let created = client.containers().create(&ticker).await.unwrap();
    client.containers().start(&container).await.unwrap();
    let before = wait_for_ticks(&client, &container, 3).await;

    let check = client
        .containers()
        .checkpoint(&container, &CheckpointOptions::default())
        .await
        .unwrap();
    assert_eq!(check.id, created.id);
    let restored = client
        .containers()
        .restore(&container, &RestoreOptions::default())
        .await
        .unwrap();
    assert_eq!(restored.id, created.id);

    let inspected = client.containers().inspect(&container).await.unwrap();
    assert_eq!(
        inspected.state.as_ref().unwrap().running,
        Some(true),
        "container is not running after restore"
    );
    let after = wait_for_ticks(&client, &container, before + 2).await;
    assert!(after > before, "counter went from {before} to {after}");
    let text = stdout_text(&client, &container).await;
    assert_eq!(
        text.lines().filter(|line| *line == "tick 1").count(),
        1,
        "the process restarted instead of resuming"
    );
}

#[tokio::test]
async fn checkpoint_export_to_file_and_import_as_a_stream() {
    let Some(client) = client() else { return };
    if !checkpoint_supported() {
        return;
    }
    let mut cleanup = Cleanup::new(&client);
    let container = name("export");
    cleanup.container(&container);

    let mut ticker = spec(&container, sh(TICKER));
    ticker.oci_runtime = Some("runc".to_owned());
    let created = client.containers().create(&ticker).await.unwrap();
    client.containers().start(&container).await.unwrap();
    let before = wait_for_ticks(&client, &container, 3).await;

    let archive = std::env::temp_dir().join(format!("prs-it-export-{}.tar", std::process::id()));
    cleanup.file(&archive);
    client
        .containers()
        .checkpoint_export_to_file(&container, &CheckpointOptions::default(), &archive)
        .await
        .unwrap();
    let size = tokio::fs::metadata(&archive).await.unwrap().len();
    assert!(size > 0, "exported archive is empty");

    client
        .containers()
        .remove(&container, &RemoveOptions::default().with_force(true))
        .await
        .unwrap();

    let imported = name("import");
    cleanup.container(&imported);
    let restored = client
        .containers()
        .restore_import(
            &imported,
            &RestoreOptions::default(),
            file_chunks(archive.clone()),
        )
        .await
        .unwrap();
    // Importing under a new name creates a new container with a new ID.
    assert_ne!(restored.id, created.id, "import reused the original ID");

    // The import takes the requested name, not the original one.
    let original = client.containers().inspect(&container).await;
    assert_eq!(
        original.unwrap_err().status(),
        Some(404),
        "the original container name exists after import"
    );
    let inspected = client.containers().inspect(&imported).await.unwrap();
    assert_eq!(inspected.id.as_deref(), Some(restored.id.as_str()));
    assert_eq!(inspected.state.as_ref().unwrap().running, Some(true));
    let after = wait_for_ticks(&client, &imported, before + 2).await;
    assert!(after > before, "counter went from {before} to {after}");
}

#[tokio::test]
async fn stats_kill_volumes_and_networks() {
    let Some(client) = client() else { return };
    let mut cleanup = Cleanup::new(&client);
    let container = name("stats");
    cleanup.container(&container);

    client
        .containers()
        .create(&spec(&container, sh("sleep 1000")))
        .await
        .unwrap();
    client.containers().start(&container).await.unwrap();

    let mut stats = client.containers().stats(&container).await.unwrap();
    let sample = tokio::time::timeout(Duration::from_secs(30), stats.next())
        .await
        .expect("no stats sample within 30 seconds")
        .expect("stats stream ended without a sample")
        .unwrap();
    assert_eq!(sample.name.as_deref(), Some(container.as_str()));
    assert!(
        sample.mem_usage.unwrap_or(0) > 0,
        "memory usage was {:?}",
        sample.mem_usage
    );
    assert!(sample.cpu.is_some(), "no CPU field in {sample:?}");
    drop(stats);

    client
        .containers()
        .kill(&container, Some("SIGTERM"))
        .await
        .unwrap();

    let volume = name("volume");
    cleanup.volume(&volume);
    let created = client
        .volumes()
        .create(&VolumeCreateOptions {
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
        .remove(&volume, &VolumeRemoveOptions::default())
        .await
        .unwrap();

    let network = name("network");
    cleanup.network(&network);
    let created = client
        .networks()
        .create(&NetworkCreateLibpod {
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
        .remove(&network, &NetworkRemoveOptions::default())
        .await
        .unwrap();
}
