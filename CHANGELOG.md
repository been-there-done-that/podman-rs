# Changelog

All notable changes to this project are recorded here.

## [0.1.0] - unreleased

- Async Unix socket client for the libpod REST API, with a configurable API
  version.
- Model types generated from the Podman 5.4.2 API specification, including
  container creation fields for user namespaces and id mappings.
- System, container, image, volume and network operations, with streams for
  logs, statistics and image pull progress.
- Checkpoint and restore, including export and import of checkpoint archives.
- Unit tests, integration tests against a local Podman service, documentation
  and continuous integration checks.
