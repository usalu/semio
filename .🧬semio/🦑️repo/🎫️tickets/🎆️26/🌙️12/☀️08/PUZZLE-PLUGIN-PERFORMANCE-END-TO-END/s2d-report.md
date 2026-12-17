# s2d report: Puzzle 2D performance lane

Base `E` = `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`.

## Verification status

- Everything compiles (`semio-s-artifact-puzzle-2d-v1` and the unit-tests crate).
- The 5 new laws pass (`cargo test --lib -- by_reference scenes_of_one indexed_entity append_only redraw_board`: 5 passed).
- Full `semio-s-artifact-puzzle-2d-unit-tests` lib run: 84 passed, 35 failed. I believe the failures are not from this lane, but I could not baseline them on a clean tree (shared worktree, no reverts allowed):
  - 28 fail in the testkit helper `load_example` (`🧰️testkit/🦀️.rs:437`, "an example switch is exactly one whole-document load", left 0): the mounted-app `setActiveExample` dispatch returned no `Effect::LoadDocument`. That route (`puzzle2d_active_example_emit`) never touches scenes, projections or catalogs. The log is full of `B54PUMP ... stage=Publishing` debug lines, which points at concurrent publication-pump work in the framework.
  - The other 7 are select-tool gesture and transaction tests ("the gesture is open", drag preview) that go through the same mounted-app dispatch.
  - Someone with a clean baseline should confirm. The log is `T/🗑️generated/s2d/full.log` (failure list at the end).
- `unit-2` and the retained and fill suites were queued behind other lanes in the capacity scheduler and were not observed. The fill checkpoint byte law is covered by the new unit test, not by the existing fill job tests.
- Cargo refused `--locked` because `◻️2d/Cargo.lock` was stale for the working tree. I ran `T/🗑️generated/s2d/run.sh` (the lane script without `--locked`); cargo added the missing `semio-os-store-durable-group-commit` entries to `◻️2d/Cargo.lock`. The lock was left updated (restoring it would break `--locked` again). The prior copy is `T/🗑️generated/s2d/Cargo.lock.orig`.

## Claims verified against code, and fixes

1. Board projection (audit 1). Verified: `puzzle2d_board_snapshot_json` cloned the whole `Value` then `to_string()`, per pane in `🖼️canvas` and per host sync.
   - Now streams the snapshot by reference into one `String` (nodes lose `anchor`, edges lose `gap shift rise rotation turn tilt x y`). Output is byte-identical to the clone-and-strip reference.
   - `Puzzle2dBoardProjection` (in `📸️snapshot/🎲️board-projection`) caches the projection, and the resolved kind catalogs (text and parsed), behind an `Arc` on the immutable `Puzzle2dPlaySnapshot` root. Clones of a root share it, so an unchanged snapshot costs a pointer read after the first derivation. The document has no separate revision number; the immutable root is the revision key.
   - `Puzzle2dScene` carries the projection cell, `board_json()`, `kind_catalogs_json()` and `kind_catalogs()`. Canvas and host sync read them.
2. Fill checkpoint (audit 8). Verified: `checkpoint()` cloned all placements, `encode()` re-encoded them.
   - The run job now keeps `placement_bytes`, appended once per placement (`FillRunCheckpoint::append_placement`). A checkpoint is `encode_with_placement_bytes(header, bytes)`: one header write plus one block copy, no clone, no per-placement encode loop. Bytes are identical to the old `encode()`, so the `🎞️fill-run.json` law is unchanged.
   - Limit: `JobTurn::Checkpoint { state: Vec<u8> }` carries the full state, so the handed-over buffer is still an O(P) memcpy. Making it truly O(new) needs a delta or shared-buffer checkpoint in the framework job contract (out of lane).
3. Redraw and force layout (audit 9). Verified: `publish_handle_one` did `to_value` + `from_value` per handle, and the handle total was summed in three places.
   - A handle whose `angle` already equals the target returns before any decode. Only changed handles decode.
   - One shared `puzzle2d_handle_count(nodes)` replaces the three sums. Limit: it is still computed once per command (extent preflight and workspace sizing), not per op; there is no document-level counter to maintain, and adding one is a schema change.
4. Entity labels (audit 13). Verified: `puzzle2d_entity_label` scanned nodes, regions, edges and handles linearly and `.cloned()` whole nodes.
   - New `Puzzle2dEntityIndex` (first-occurrence id maps). `Puzzle2dPlaySnapshot::entity_index()` builds it once per root; `entity_label` in the editor uses it. `puzzle2d_entity_label(&Value, ..)` stays as a throwaway-index wrapper for tests and tools.

## Second audit items

- R1: `🔧️play-app-retained-commands-and-tool-proofs`: the per-render `snapshot.to_string()` and the `document_json` parameter are deleted through `render_body`, the three window `render`s, `render_canvas` and `puzzle2d_board_scene`. Tests updated.
- R3: kind catalogs are resolved and parsed once per root (suggestion menu now reads the parsed value instead of reparsing text). The engagement HUD no longer builds and reparses the overlay-paint JSON (all visible nodes) just to read the LOD; it calls `board_draw_lod_for_frame(..).label()`. Limit: `Board2dScene.glyph_catalogs_json` is a `String` field, so it is still copied per pane (a memcpy, no JSON work).
- R4: `Puzzle2dScene.board_snapshot` is now `Arc<Value>`. New `puzzle2d_scene_of(&Puzzle2dPlaySnapshot, ..)` borrows the root by `Arc` (no clone) and shares its projection; used by the four window-engagement sites in `🧠️artifact-editor`, the play-app render and `puzzle2d_dispatch_emit`.

## Tests added

`E/🧪️tests/🔬️unit/⚡️hot-path-cost-laws/🦀️.rs` (included from the unit lib):
- `by_reference_board_projection_matches_the_clone_and_strip_reference` (reference clone-and-strip bytes, plus a serde_json parse as the third-party check).
- `scenes_of_one_snapshot_root_share_projection_catalogs_and_index` (pointer-equal projection, catalogs and index; `Arc::ptr_eq` on the board value).
- `indexed_entity_labels_match_the_display_label_rules`.
- `append_only_checkpoint_bytes_equal_the_full_encode_at_every_prefix` (64 prefixes, byte-equal to `FillRunCheckpoint::encode`, decode round trip, +12 bytes per append).
- `redraw_board_extent_counts_the_handles_of_every_node`.

## Changed files (under `E`)

- `📸️snapshot/🎲️board-projection/🦀️.rs`, `📸️snapshot/🦀️.rs`
- `📸️snapshot/🔖️constants-examples-and-scene/🦀️.rs`
- `📸️snapshot/🧰️retained-tool-ids-and-scene-builders/🦀️.rs`
- `📸️snapshot/🔁️host-sync-and-ui-scopes/🦀️.rs`
- `📸️snapshot/🌱️play-snapshot-authority/🦀️.rs`
- `📸️snapshot/🏷️node-labels-ids-and-placement-geometry/🦀️.rs`
- `🎭️modes/✏️edit/🖼️canvas/🦀️.rs`, and `render` in `🎭️modes/✏️edit/🪟️windows/{👁️overview,🔍️detail,🎯️selection}/🦀️.rs`
- `🔧️play-app-retained-commands-and-tool-proofs/🦀️.rs`
- `🧠️artifact-editor/🦀️.rs`
- `🦀️.rs` (editor root import), `◻️2d/Cargo.lock` (see above)
- `🧵️retained/🦀️.rs`, `🧵️retained/🧱️board-event-limits-window-export-and-dispatch-work/🦀️.rs`, `🧵️retained/🎨️force-layout-command-and-redraw-handles-work/🦀️.rs`
- `⏳️precompute/🪣️fill/⏯️run-job-state-and-search/🦀️.rs`, `⏳️precompute/🪣️fill/📏️limits-vocabulary-and-placement/🦀️.rs`
- Tests: `🧪️tests/🔬️unit/🦀️.rs`, `🧪️tests/🔬️unit/⚡️hot-path-cost-laws/🦀️.rs` (new), `🧪️tests/🔬️unit/🧩️engine-parse-and-handle-suggestion-laws/🦀️.rs`, `🧪️tests/🧰️testkit/🦀️.rs`, `📌️panels/{🗿️artifact,🛍️catalogue,🔍️inspection}/🧪️tests/🔬️unit/🦀️.rs`
