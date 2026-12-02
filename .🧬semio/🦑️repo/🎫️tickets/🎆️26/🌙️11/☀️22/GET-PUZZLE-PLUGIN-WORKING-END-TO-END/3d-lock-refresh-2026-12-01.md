# Puzzle 3D Lock Refresh

Offline Cargo metadata resolution refreshed the existing 3D lock without changing registry versions. Its complete diff removes four edges from `semio-plugin-instance-original-typing`: `semio-framework-tool-typing-edit`, `semio-framework-trace`, `semio-plugin-tool-run-operations`, and `serde_json`. Those four are dev-dependencies in that package's manifest; the remaining entry matches its ordinary dependencies.

Full `cargo metadata --offline --locked --format-version 1` completed successfully through a 512 MB `repo capacity` reservation. No build or test was run.
