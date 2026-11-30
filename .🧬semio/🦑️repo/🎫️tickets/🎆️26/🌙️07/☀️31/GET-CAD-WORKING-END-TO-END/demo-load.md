# Cad Demo load: where the ~65k units come from (read-only analysis, nothing compiled or run)

## What the "units" are (proven by reading)
- Status text "Loading document: N of M" is `DocumentArchiveLoadStatus.completed/total` (`$R/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs:310-385`): `completed = settled + history fold + replacement stages + member passes + decoded`, `total = members + 1 + fold.1 + decoded`.
- `decoded` adds `progress.copied_items` of EVERY store-replacement step (`🧵️instance/📄️docs/📥️staging/🪜️maintenance-ladder/🦀️.rs:410-421`, `store-replacement-initializer-and-retirement/🦀️.rs`: initializer job delta, member open, closure, candidate views, retirement of the displaced store, each item/owner one step, many `copied_items: 1`).
- So a unit is one retained-ownership step (copy or retire of one owner), NOT an event and NOT a history operation.

## The Demo document has no events
- Browser path: `setActiveExample` (`$A/✏️editor/🎮️commands/🗺️model-definition/🦀️.rs:27`) parses the 5-line Demo DSL (`$A/📚️examples/🎬️demo/🖼️assets/🗣️.dsl.semio`, 1.9 KB), then `reset_document_effect` (`$A/✏️editor/🧰️kit/🦀️.rs:494`) = `encode_pack(scene)` + `empty_document_spr`. History fold = 0 operations; the parent snapshot is tiny (1 node, 4 pane handles, 4 reference rows).
- All size comes from the four composed pane children, born from the genesis catalogue (`$A/🚪️io/🗺️geometry-import/🦀️.rs` `cad_genesis_child_pack`, `cad_bundled_pane_scene`): 24 `SemioModelElement`s (1 shape, 11 building, 1 energy, 11 structure). Each element carries 10 placement numbers plus a `cad` property set (about 9 to 12 properties) plus one `cad.primitive` set (3 text properties) (`$A/🧬️schema/📐️geometry/🦀️.rs:731 model_element_from_cad_object`). Roughly a thousand to a few thousand value nodes per pane. I could NOT derive 65 247 from that by reading: the multiplier (passes per node: encode, decode, initializer clone, member open, closure, candidate view, retirement of old store) lives in the framework retained-ownership machinery and needs one measurement. Unproven: that the units are per value node.
- Not events: the "default document built as many edits" hypothesis is false for the Demo and the forest (genesis envelopes, `empty_document_spr`, no mutations).

## Why a unit costs ~0.4 ms in the browser (28-32 s / 65k) — hypotheses, unmeasured
- The host drives the load with one `PollDocumentArchiveLoad` per guest turn (`$R/🧰️framework/🔨️modules/🧾️app-channel/🗃️archive-load-host/🟦️.ts`), and every poll calls `showLoad` -> `historyStore.update` (`ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts:51`), a React store update per poll. Per-poll cost times polls is the likely wall driver; units per poll is bounded by the turn grant (`maximum_items`). Not measured, nobody looked at polls per load.
- Pack and spr cross the wire as `Array.from(Uint8Array)` (`hub-port-and-document-backbone/🟦️.ts` `loadDocumentPair`): minor, the parent is small.

## Cad-specific waste found by reading
1. `CadComposedPanes::compose` cloned the whole genesis `CadGeometry` (about 1000 vertex/edge/wire/face structs per pane) for every pane on every `CadPlayView::of` (each render and each handle) and `cad_commit_scene`, and then threw it away whenever no brep child binds (always, for the Demo). FIXED: the clone now happens only for a pane with a bound brep child; result identical (`owned_geometry` was `None` exactly when no brep matched).
2. `compose` still rebuilds all four `CadObject` lists from the pane children on each view; `cad_commit_scene` needs one pane but composes four. Not changed (needs a per-pane entry point and call-site changes).
3. Every element writes all defaults (`hasOrientation`, `hasScale`, `visible`, `locked`, 3 extent numbers): reading folds them back to defaults, so omitting default-valued properties would cut nodes per element, but it changes the genesis pack content (and fixtures/oracles). Not done.
4. `world_meshes_json` cache invalidation and tessellation were not analysed (not in the load path; load only builds `CadObject`s via `objects_from_host_snapshot_model`, which imports the brep geometry once into a `OnceLock` catalogue).

## Comparison with FEM / puzzle / speed-floor ticket
- The speed-floor ticket (`$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️28/GENERATED-RECORD-CODECS-WITH-ROUND-TRIP-LAWS-AND-A-FIRST-OPEN-SPEED-FLOOR/first-open-speed-floor.md`) measures guest fuel per second of the owned interpreter on the dag editor: a throughput floor (8 M fuel/s), never measured on this host (probe never compiled). It says nothing about records per document load. I found no recorded FEM 3D or puzzle load numbers in the ticket tree; no comparison is possible without running them with the new measuring helper.

## What I changed
- `$R/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧪️artifact-app-laws/🎟️fixture-dispatch-steps-and-document-loading/🦀️.rs` (untouched since 12:32): new `DocumentLoadMeasure {polls, completed, total}`, `settle_document_archive_load_measured`, `load_document_measured`; `settle_document_archive_load` now delegates (same behavior). Re-exported in `.../🧪️artifact-app-laws/🦀️.rs`.
- `$A/🚪️io/🗺️geometry-import/🦀️.rs` (`compose`, win 1 above).
- New test `$A/✏️editor/🧪️tests/🔬️unit/📈️load-budget/🦀️.rs` (registered in `.../🔬️unit/🦀️.rs`): loads the default document and the parsed Demo through the real archive load and asserts `completed == total`, `demo.total <= 65_247` (the browser number, as a ceiling, NOT wall clock) and `default.total <= demo.total`. The failure message prints both measures.

## How to run (lane A, `/Users/ueli/t/cad-test`)
```
sh $T/rust-native.sh test -p semio-s-artifact-cad-cad-editor --lib load_budget
sh $T/rust-native.sh test -p semio-s-artifact-cad-cad-editor --lib history_and_convergence
sh $T/rust-native.sh test -p semio-s-artifact-cad-cad-editor --lib forest_mesh_and_schema
```
First command is the measurement: to read the native record count make it fail once by temporarily lowering the constant to 1 (the message prints `DocumentLoadMeasure {polls, completed, total}` for Demo and default), then set `DEMO_LOAD_RECORD_BUDGET` to the measured value. The framework helper change makes `semio-plugin` (testing laws) and every dependent rebuild.

## Unverified
- Nothing compiled or run (no cargo lane): the framework helper, the compose rewrite and the new test are uncompiled. Likely compile risks: `?` converting `Fault` into `OriginalTurnFailure` in the helper (same pattern as the existing `law_load_running(..)?` in that function), closure borrow in `compose`, name resolution of `pack`/`CadMutation` in the new test (same `use super::*` chain as the history tests).
- The native record count of the Demo load, whether it equals the browser's 65 247, polls per load, and the wall cost per poll are all unknown. The budget constant is the browser value, so the test only guards regressions until measured.
- Next measurement to prove the real cause: log polls and `completed` per poll; then test whether eliding default pset properties (item 3) or batching `historyStore.update` per animation frame cuts the wall time.
