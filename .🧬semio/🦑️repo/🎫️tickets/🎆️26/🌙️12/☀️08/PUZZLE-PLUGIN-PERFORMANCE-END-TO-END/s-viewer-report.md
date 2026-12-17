# Lane s-viewer report (R6, R7, R8, R12)

## Changes
- R6 3D `🧊️main/🦀️.rs`: instances are streamed into one `Vec<u8>` with `serde_json::to_writer` per scalar (same key order and float spelling as the old `json!` tree). The mesh URL set uses a `BTreeSet<&str>` instead of cloning, sorting and deduping a `Vec<String>`. `(instances, meshes)` is memoized in a thread-local single slot, keyed by a content fingerprint over exactly the object fields the payloads read. An unchanged document re-renders without rebuilding.
- R7 2D `🎲️board/🦀️.rs`: the `mesh_from_kind` registry and the camera and selection strings are built once per process (`OnceLock`). Instances are written directly with no per-node `DslValue`. They are memoized by node fingerprint (`cached_instances_json`, `instances_build_count`).
- R8 5D `◻️2d/🦀️.rs`: the board fixture is written directly (no `Value` tree and no `json!` per grip). The camera, glyph catalogs and brush weights are `const` strings. `cached_board_snapshot_json` is memoized by fingerprint (`board_snapshot_build_count`). The fixture was serialized twice per render (snapshot plus catalogs); it is now built once or cached.
- R12 5D `🧊️3d/🦀️.rs`: the scale is written directly (no DSL round trip). The instance and mesh payloads are written directly. The fallback mesh registry (constant) is a `OnceLock`, and the camera is a `const`. `(meshes, instances)` is memoized (`cached_scene_json`, `scene_build_count`). The shared helpers (`put_str`, `put_f64`, `put_numbers`, `fingerprint`, `memoized`) live in the 5D board2d file with `pub(in super::super)` visibility.

## Caching limit
`Viewer::render` hands the window only `&Snapshot` and the locale, with no revision id. The cache is therefore keyed by a 64-bit content fingerprint (SipHash over the read fields). This is O(n) with no allocation or float formatting, and it skips the dominant cost. A fingerprint collision would show a stale scene (probability about 2^-64). A true revision key needs the framework to pass the document revision to `Viewer::render`; this is a follow-up for the framework lane.

## Tests (pin equality with the old output and the caching)
Each viewer keeps the old implementation inside its tests as a reference oracle and asserts byte-identical output on empty, rich (escapes, control chars, 1e21, -0.0, hidden/locked, missing shapes) and duplicate-URL documents. Each also asserts that a second render with an unchanged snapshot does not rebuild and that a changed snapshot rebuilds exactly once. 2D also pins that the mesh registry is a single static.
- 3D: `streamed_payloads_equal_the_value_tree_reference`, `unchanged_document_does_not_rebuild_scene_payloads` (7 passed).
- 5D (in the diff crate mirror): 13 passed, including the new equality, constants and cache tests.
- 2D (mutations crate): 6 passed.

## Files
- ✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/…/👁️viewer/🎭️modes/👁️view/🪟️windows/🧊️main/🦀️.rs and its 🧪️tests/🔬️unit/🦀️.rs
- ✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/…/🪟️windows/🎲️board/🦀️.rs and its tests
- ✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/…/🪟️windows/◻️2d/🦀️.rs and 🧊️3d/🦀️.rs and their tests

Logs: `🗑️generated/s-viewer/`.
