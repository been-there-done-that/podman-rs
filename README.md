# podman-rs

`podman-rs` is an async Rust client for Podman's native (libpod) REST API. It
speaks HTTP/1.1 over a Unix socket with tokio and hyper. The model types are
generated from Podman's API specification.

Tested with Podman 5.4.2. The default API version is `v5.0.0` and can be
changed with `with_api_version`.

## Quick start

```rust
use podman_rs::{Podman, models::SpecGenerator};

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

    podman.containers().remove(&created.id, &Default::default()).await?;
    Ok(())
}
```

## Features

- System: ping, version and info.
- Containers: create, start, stop, kill, remove, inspect, list, wait,
  demultiplexed logs and statistics as streams, checkpoint and restore in
  place, and checkpoint export and restore import to or from files and byte
  streams.
- Container creation uses the generated `SpecGenerator`, including
  `idmappings` and `userns` fields.
- Images: pull with a progress stream and optional registry authentication,
  list and remove.
- Volumes and networks: create, list, inspect and remove.
- Errors carry Podman's JSON message and the HTTP status code.

All API calls use paths of the form `/v5.0.0/libpod/...`.

## Regenerating models

The checked-in `crates/podman-rs/src/models/generated.rs` is produced from the
Swagger 2.0 specification in `spec/`. The converter needs Python 3 and PyYAML;
the generator uses the Rust `typify` crate and `rustfmt`.

```sh
python3 tools/swagger-to-schema.py \
    spec/swagger-v5.4.2.yaml spec/podman-definitions.schema.json
cargo xtask
```

To use another Podman version, put its Swagger file under `spec/` and pass it
to the converter. The converter skips definitions that are only aliases of
another definition, drops formats that would require extra dependencies, and
adds a small deserializer so that `null` maps and lists are accepted. The
generator then formats both passes of the output, so regeneration is stable.

A few response types are not described in the specification and are written by
hand in `crates/podman-rs/src/models/extra.rs`: `CheckpointReport`,
`RestoreReport` and `StatsSample`.

## Tests

Unit tests need no services:

```sh
cargo test -p podman-rs --lib
```

Integration tests only run when `PODMAN_SOCKET` is set. Start a service owned
by the test, run the tests, then stop it:

```sh
systemd-run --unit prs-podman podman --runtime runc system service \
    --time=0 unix:///run/prs-podman/podman.sock
PODMAN_SOCKET=/run/prs-podman/podman.sock \
    cargo test -p podman-rs --test integration
systemctl stop prs-podman
```

Integration tests name their containers, volumes and networks with a `prs-`
prefix and remove them afterwards. Checkpoint tests use the runc runtime.

## Licence

MIT. See `LICENSE`.
