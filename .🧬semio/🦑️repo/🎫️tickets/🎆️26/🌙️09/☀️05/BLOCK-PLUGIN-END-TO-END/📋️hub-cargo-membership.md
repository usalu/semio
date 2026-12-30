# Hub Cargo workspace membership

Added the ten missing inherited workspace dependencies for the existing Norm editor/viewer members and Sourcing editor/viewer members in `🌎️hub/Cargo.toml`. A scan of hub manifests found no further missing inherited keys. `cargo metadata --no-deps` for the hub workspace passed in run `20261229T170151863Z-68831-nztesw`. Full dependency resolution and build were not run.
