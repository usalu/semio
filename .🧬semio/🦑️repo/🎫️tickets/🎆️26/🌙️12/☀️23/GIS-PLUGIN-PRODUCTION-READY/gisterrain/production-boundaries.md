# Terrain source and lock boundaries

The production terrain editor exceeded the default Rust source closure with 270,472 physical bytes and 4,071 active WASI lines. The terrain inference package exceeded it with 36 files, 306,980 bytes and 5,473 active WASI lines. Limits are 32 files, 262,144 bytes and 4,000 lines.

Overlay edit commands now live in their own terrain workspace package. Their integration tests remain mounted by the terrain editor; the exported command behavior is unchanged. The editor host-test closure still exceeded the defaults after this extraction (4,747 lines and 278,732 bytes) and was handed off for further work.

The snapshot package now owns the terrain snapshot and imported-map types, their native pack, DSL and SQLite implementations, elevation editing, scene export and the GeoJSON codec. Inference reexports those modules, preserving existing consumers. Keeping trait implementations alongside the snapshot owner satisfies Rust orphan rules. Existing module tests move with the corresponding source mounts. The inference host-test closure measured 3,879 of 4,000 active lines after the split.

Both `repo limits 🌎️hub/Cargo.toml` and `repo limits ✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.toml` exited successfully with no findings after path-only lock reconciliation. The Hub lock also gained the currently declared block editor to block hubs dependency. The terrain lock gained seven existing path packages and reconciled the other 22 reported current path edges using the Hub lock and direct manifests, without upgrading registry packages. Terrain workspace `cargo metadata --locked --offline --no-deps` exited successfully. Full resolver validation and compiler/test results must be recorded separately; source accounting does not prove a successful build.

The GIS services workspace lock contained no terrain packages. It lacked the map transfer package and its editor edge; both were added from the current Hub graph, and its root `repo limits` check exited successfully. Snapshot runtime dependencies were subsequently reduced to the packages referenced by its owned implementation, with both lock rows updated accordingly.

Rechecking after dependency cleanup: direct snapshot and inference manifest `repo limits` checks exited 0; inference is near its host-test line ceiling at 3,879 lines. Both new package manifests have all explicit path dependencies present, and their repository-relative paths are 136 and 147 UTF-16 code units. Full locked Cargo metadata was submitted, but remains queued at the host capacity gate.
