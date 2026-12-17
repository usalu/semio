# Raster Workspace Inheritance

The Raster format-bridges member inherits `semio-os-host-media-raster`, but its explicit Raster workspace omitted the dependency. The workspace now points to the existing OS host media-export-raster crate, whose package name matches the inherited key.

Cargo metadata completed successfully with `--no-deps --offline --locked` through `repo tools exec --light`, without building. An independent Python `tomllib` check confirmed explicit workspace membership, the member's inherited flag, the resolved path and the target package identity. The metadata output is transient ticket-generated evidence.
