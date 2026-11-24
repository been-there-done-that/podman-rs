# podman-rs

`podman-rs` is an async Rust client for Podman's native (libpod) REST API. It
speaks HTTP/1.1 over a Unix socket with tokio and hyper. The request and
response models are generated from Podman's API specification.

The default API version in request paths is `v5.0.0`. Change it with
`Podman::with_api_version`.

## Quick start

The same example is compiled as a doctest in `crates/podman-rs/src/lib.rs`.

```rust
use podman_rs::{Podman, RemoveOptions, models::SpecGenerator};

#[tokio::main]
async fn main() -> Result<(), podman_rs::Error> {
    let podman = Podman::unix("/run/podman/podman.sock");

    println!("ping: {}", podman.system().ping().await?);

    let spec = SpecGenerator {
        name: Some("prs-example".to_owned()),
        image: Some("docker.io/library/alpine:latest".to_owned()),
        command: vec!["echo".to_owned(), "hello".to_owned()],
        ..Default::default()
    };
    let created = podman.containers().create(&spec).await?;
    podman.containers().start(&created.id).await?;
    let code = podman.containers().wait(&created.id).await?;
    println!("exit code: {code}");

    podman.containers().remove(&created.id, &RemoveOptions::default()).await?;
    Ok(())
}
```

## Features

- System: ping, version and info.
- Containers: create, start, stop, kill, remove, inspect, list and wait.
  Logs and statistics are streams. Checkpoint and restore in place, and
  checkpoint export and restore import, to or from files or byte streams.
- Container creation uses the generated `SpecGenerator`, including the
  `idmappings` and `userns` fields.
- Images: pull with a progress stream and optional registry authentication,
  list and remove.
- Volumes and networks: create, list, inspect and remove.
- Errors carry Podman's JSON message and HTTP status code.

## Behaviour to know about

- **One connection per request.** The client opens a new Unix socket connection
  for each request and closes it when the response (or stream) ends. There is
  no connection pool. `Podman` is cheap to clone and can be shared between
  tasks.
- **Already started or stopped.** `containers().start` and `containers().stop`
  return `StateChange`. Podman answers `304 Not Modified` when the container is
  already in the requested state. That is `Ok(StateChange::Unchanged)`, not an
  error.
- **Errors.** A non-2xx response is `Error::Api` with Podman's message, optional
  cause and status. Podman can also report a failure inside a stream that
  started successfully. A failed image pull is an `Error::Stream` item in the
  `PullStream`.
- **Logs and TTY.** Podman sends container output with an 8-byte frame header
  when the container has no terminal, and as raw bytes when it has one.
  `LogsOptions::format` defaults to `LogFormat::Auto`, which inspects the
  container first and picks the right reader. A container with a TTY produces
  `LogSource::Stdout` entries only, because there is no separate stderr. Pass
  `LogFormat::Raw` or `LogFormat::Multiplexed` to skip the inspect request when
  the TTY setting is already known. A malformed or truncated frame is an
  `Error::Protocol` item.
- **Statistics.** `containers().stats(name)` uses
  `GET /libpod/containers/stats`, the replacement for the deprecated
  per-container endpoint. Each item is the generated `ContainerStats`.
- **Image names.** Image names keep their `/` and `:` characters in request
  paths, because Podman matches them with a greedy pattern. The encoding is
  unit tested, but it has not been checked against a live service yet.
- **Checkpoints.** Checkpoint and restore need a root Podman service with CRIU
  installed. Archives are streamed: `checkpoint_export_to_file` writes chunks as
  they arrive, and `restore_import_from_file` uploads the file in chunks.
- **Secrets.** `AuthConfig` does not print its password or tokens with `Debug`.
- **Compatibility.** The integration suite was written for Podman 5.4.2. The
  client has not been verified against other Podman versions. See Tests.

## Regenerating models

The checked-in `crates/podman-rs/src/models/generated.rs` is produced from the
Swagger 2.0 specification in `spec/`. The converter needs Python 3 and PyYAML.
The generator uses the Rust `typify` crate and `rustfmt`.

```sh
python3 tools/swagger-to-schema.py \
    spec/swagger-v5.4.2.yaml spec/podman-definitions.schema.json
cargo xtask
```

To use another Podman version, put its Swagger file under `spec/` and pass it
to the converter. The converter skips definitions that are only aliases of
another definition, drops formats that would need extra dependencies, and adds
a small deserializer so that `null` maps and lists are accepted. The generator
formats both passes of its output, so regeneration is stable. CI regenerates
the models and fails if the checked-in file differs.

Some types are not in the specification and are written by hand in
`crates/podman-rs/src/models/extra.rs`: `CheckpointReport`, `RestoreReport`,
and the `Debug` and helper impls for `AuthConfig` and `NamespaceMode`.

The types in `podman_rs::models` are a curated set. Everything generated is
under `podman_rs::models::generated`. Those names follow the Podman spec and may
change between Podman versions.

## Tests

Unit tests and doctests need no service:

```sh
cargo test -p podman-rs
```

The client-level tests use a fake Podman on a temporary Unix socket. They cover
error mapping, `304` and `204` handling, streaming logs (framed and TTY), the
stats and pull streams, and checkpoint file transfer.

The integration tests in `crates/podman-rs/tests/integration.rs` need a running
Podman service. They run only when `PODMAN_SOCKET` is set to its socket path.
The tests cover:

- system ping, version and info;
- pulling an image, and a pull of a missing image, which must fail;
- the container lifecycle, exit codes, logs, and stop of an already-stopped
  container (`304`);
- a TTY container and its logs;
- explicit UID and GID mapping (rootful service);
- checkpoint and restore in place, and checkpoint export and import through
  streams (root service with CRIU; skipped otherwise);
- statistics, kill, volumes and networks.

Each test names its resources `prs-it-<test>-<pid>`, and cleanup removes only
those names through this crate's own API.

Rootless service, for everything except checkpoints:

```sh
podman system service --time=0 unix:///run/user/$(id -u)/prs-podman.sock &
PODMAN_SOCKET=/run/user/$(id -u)/prs-podman.sock \
    cargo test -p podman-rs --test integration
```

Checkpoint tests need a root service with CRIU installed. Start one with
`sudo podman system service --time=0 unix:///run/podman/prs-podman.sock`, then
set `PODMAN_SOCKET` to that path. They are skipped when the test process is not
root or `criu` is not on `PATH`.

Continuous integration runs the same suite on an Ubuntu runner. The runner's
Podman version may differ from 5.4.2.

## Licence

MIT. See `LICENSE`. The API specification in `spec/` is from the Podman project
under the Apache License 2.0. See `NOTICE`.
