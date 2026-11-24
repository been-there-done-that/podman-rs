# Changelog

All notable changes to this project are recorded here.

## [0.1.0] - unreleased

- Async client for the libpod REST API over a Unix socket, with a configurable
  API version. One connection is opened per request; there is no pool.
- Model types generated from the Podman 5.4.2 API specification. The public
  API re-exports the types it uses; the full generated set is under
  `models::generated`.
- System, container, image, volume and network operations.
- `start` and `stop` return `StateChange`; Podman's `304 Not Modified` is
  reported as `StateChange::Unchanged`, not an error.
- Logs from the libpod endpoint are always demultiplexed, for TTY containers
  too. `LogFormat::Raw` is an escape hatch that skips header parsing.
- Statistics use `GET /libpod/containers/stats`, the replacement for the
  deprecated per-container endpoint.
- Failures reported inside a successful stream, such as a failed image pull,
  are returned as `Error::Stream` items.
- Checkpoint and restore in place, and checkpoint export and restore import
  that stream archives to and from files or byte streams.
- Option structs are `#[non_exhaustive]` and built with `with_*` setters.
  `Error` is `#[non_exhaustive]`.
- Registry credentials are not printed by `Debug`.
- Unit tests and doctests need no service. Client-level tests run against a
  fake Podman on a temporary socket.
- Integration tests in `tests/integration.rs` need a Podman service and run only
  when `PODMAN_SOCKET` is set. They have not yet been run against a live Podman
  5.4.2 service in this repository. CI runs them on a rootless service on
  Ubuntu 24.04, which packages an older Podman, and the checkpoint tests skip
  there because they need root and CRIU.
- CI checks formatting, clippy, unit tests and doctests, and that the generated
  models match the specification.
