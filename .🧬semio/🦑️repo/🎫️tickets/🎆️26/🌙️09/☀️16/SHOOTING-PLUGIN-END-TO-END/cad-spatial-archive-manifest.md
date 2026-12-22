# CAD Spatial Archive Manifest

The managed Shooting React boot failed while Cargo loaded the Hub workspace from immutable snapshot `7ec789b1eac7`. The workspace pointed at the existing CAD spatial-archive Rust source's package directory, but its `Cargo.toml` was missing. The live CAD workspace already listed both the package member and its dependency alias.

The restored manifest targets the existing archive implementation and uses the workspace's package defaults and dependency aliases. It declares the 15 normal dependencies in the Hub lock and the two test dependencies in the CAD lock. The existing lockfiles required no edits.

Pinned Cargo completed full locked, offline Hub metadata for `wasm32-wasip2`, including resolution of the spatial archive and its CAD I/O consumer. It also read the standalone CAD workspace with locked, offline `--no-deps`. Full standalone CAD resolution requires the locked `syn 2.0.117` release in the local registry. I cancelled the two queued managed metadata queries after the pinned Cargo checks to free their place in the browser build queue.
