# GIS terrain import package gap

The terrain artifact's Cargo manifest and its relocated-engine test crate both refer to `semio-s-artifact-gis-gisterrain-import-formats` at the same deserializers package location. Both Rust roots re-export its glTF, OBJ, STL, PLY, LAS, DWG and DXF modules. The dependency is therefore not demonstrably obsolete.

The expected deserializers directory contained nine per-format Rust source files, including those seven formats, but lacked its package manifest and crate root. Each of the seven wrappers calls the already-public inferences exchange with matching signatures. The aggregate manifest and wiring now mount those authored wrappers and reuse the inferences snapshot and exchange, with no cycle. The workspace already listed the aggregate. JSON and TXT imports and the export leaves are already mounted in inferences.

The editor manifest also required `semio-s-artifact-gis-gisterrain-editor-presentation`, whose package root was absent. Its two authored panel sources and the authored terrain demo now mount in that package, using the existing inferences snapshot and the original `gis3d-play` identity confirmed from HEAD. Both package members were already listed in the workspace.

The neutral ticket verifier `gisterrain-aggregate-check.mjs` failed on each missing crate root before the changes and passes afterward. Lightweight offline Cargo metadata requests with `--no-deps` now succeed for the terrain workspace and for Hub with `--locked`. These do not resolve the full dependency graph or compile either crate; no heavy build was started.

Files created: the Cargo manifest and Rust root under `🚪️io/📥️import/🧩️deserializers/📦️packages/🦀️rust` and `🚪️io/📥️import/🧩️deserializers`, respectively; the Cargo manifest and Rust root under `✏️editor/📌️panels/📦️packages/🦀️rust` and `✏️editor/📌️panels`, respectively; and the ticket verifier. No workspace membership edit was needed.
