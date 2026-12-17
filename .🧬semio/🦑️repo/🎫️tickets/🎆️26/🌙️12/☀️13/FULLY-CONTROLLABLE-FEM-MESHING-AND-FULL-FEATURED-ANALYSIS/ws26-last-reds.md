# 🟢️ Workstream 26: the last reds of the FEM plugins (2026-12-14)

Lanes `m2` (2D) and `m3` (3D), `-j 4`, debug, offline, drivers `ws19-run.sh`, `ws19-run-3d.sh`, `ws26-3d.sh`. Reds at start: 2 cancellation tests (2D and 3D `snapshot-tests`), 2 budget tests (2D `snapshot-tests`), the 3D declared-verb example for `patchMeshSize`/`removeMeshSize`.

## 1. Cancelled receiving closes to its exact terminal

Facts found by driving every cancellation prefix (`cut` = the n-th observer call answers "cancel"): 2 944 observer calls make one uncut receive; cuts 0..1036 closed, the first red was cut 1037. A debug print of the receiving owner after every turn showed three independent strand points, none of them in the close path itself:

| Strand point | Root cause | Fix (framework, general) |
|---|---|---|
| The driver loop cancels between two turns while a slot action is recorded but unsettled (`NativeReceiveSlot::advance` returned an `Ok` turn with `advance_pending()` true) | `begin_close_demand` and `close_borrowed` refuse a pending action by design (only a turn under `settle_original` may continue it), and the close path has no source, witness or body to continue it | `NativeDecodeControl::hold_custody(bool)` (🌱️value 🛬️decode): while a slot reports a recorded action, `checkpoint()` answers `Ok` like under `settle_original`; cancellation lands only before fresh work, never between two turns of one action |
| The observer cancelled inside the action itself (every `charge` calls `checkpoint`) | the same: the action stays half recorded and the next turn then cannot make progress (the driver reported the unrelated `snapshot cursor original grant cannot admit its frontier`) | `NativeReceiveSlot::advance_turn` holds custody from the checkpoint that admits a fresh action; `NativeReceiveSlot::advance` re-publishes `advance_pending()` as the custody state at the end of every turn (`🌳️value/🦀️.rs`) |
| The last observer call (cut 2943) sat in `submit_frame`, after `publish_output` had moved the owner into the caller's slot | a cancel after publication reported `Canceled` with a published output, which the law forbids (`published.is_none()` on cancel) | `snapshot_admission!` posts the already performed publication receipt under `settle_original` (`🚪️io/⏱️control/🛫️snapshot/🦀️.rs`): a performed effect settles, it is not cancelled |

The test helpers needed no recovery turn: the receiver is never left pending by a cancel, so the close path stays strict (it still refuses a half-recorded action).

Constructors of `NativeDecodeControl` in `🎟️work`, `🏭️construction`, `🧬️child` and the effect observer carry the new `custody` field.

Result: all 2 944 cancellation prefixes close without a panic and without publication.

## 2. Budget tests

Measured with an unlimited grant (temporary measuring tests, removed):

| Run | Items | Copied | Retained | Released |
|---|---|---|---|---|
| 2D 10 000 nodes | 2 144 419 | 842 199 062 (803 MiB) | 360 271 944 | 358 733 936 |
| 3D 10 000 nodes (the 3D owner's measurement, already in its test) | 2 184 419 | 844 639 014 (805 MiB) | 361 071 936 | 359 533 928 |
| 2D chain 1 024 | 241 803 | 87 089 656 | 167 273 570 | 167 063 130 |

The excess is not 2D specific: one node row costs 214 copied items and about 84 KB of copy through the receiving frames (capture, bind, reserve, seed, id string pages, three scalar fields, publish, retire), the same for 2D and 3D. The 3D twin already carried a grant derived from its measurement (copy 1 280 MiB, capacity and release 512 MiB); the 2D test still had 512 MiB and stopped at 536 868 803 copied bytes with the wallet exhausted. No excess copy was removable in the plugin: the cost is the framework frame cost per row, identical in both dimensions.

| Test | Change |
|---|---|
| `actual_owner_receives_a_ten_thousand_node_fixture_with_bounded_identity_work` | copy grant 1 280 MiB (1.59 x the measurement), capacity and release 512 MiB (1.5 x), docstring states the measurement, as in 3D |
| `actual_chain_receiving_identity_and_reference_work_scales_below_threefold` | own `chain_wallet()` (copy, capacity, release 256 MiB = 1.6 x the 167 MB measurement) and a 256 MiB native control; the law (items and work scale below 3 x) is unchanged |

## 3. 3D declared verbs `patchMeshSize` and `removeMeshSize`

Mirrors the 2D fix of ws19:

- the bundled 3D demo (`🖼️assets/🎬️demo/🗣️.dsl.semio`) carries a real `mesh` block with the mesh size `ms0` on the slab node `sc0` (size 1 = the solid size, so nothing is refined);
- `resolve_target` (add-mesh-size) refuses coordinates on a node, element or solid target and a target id on a point (`fem3d.mesh-size.target-ambiguous`), `patchMeshSize` normalises the retarget to the kind it patches;
- the example fixture patches and removes `ms0`; the law drops its `is_conditional_mesh_size_argument` exemption, so every declared argument of both verbs is proven to act;
- tests that assumed a demo without sizes read the extra row: add (`ms0` row first, new ambiguity refusals), patch (`sizes[1]`), remove (`["ms0","b"]`), remove-selection (coordinates only for the point), mesh panel (`sizes.clear()` for the empty list).

## Results

| Target | Pass | Fail |
|---|---|---|
| 2D `semio-s-artifact-fem-2d-snapshot-tests` (lib) | 43 | 0 |
| 3D `semio-s-artifact-fem-3d-snapshot-tests` (lib) | 46 | 0 |
| 3D `semio-s-artifact-fem-3d-model` | 22 | 0 |
| 3D `semio-s-artifact-fem-3d-editor` (lib 11, editor_app 128, editor_app_2 139, live cleanup 6, pane smoke 3) | 287 | 0 |
| 2D full workspace `cargo test --workspace --no-fail-fast` (parallel) | 1 650 | 1 (`the_mounted_estimate_of_a_heated_plate_follows_the_cold_loop`, see below) |
| 2D `semio-s-artifact-fem-2d-editor-session` (lib, `--test-threads=1`) | 57 | 0 |

The one parallel red of the workspace run is the known visual slot sharing of the mounted adaptive set (`fem2d.visual-snapshot-capacity`, documented in `ws27-adaptive-gaps.md`): the mounted visual slots are shared by parallel sessions of one test process, so two adaptive tests (`the_mounted_estimate_of_a_heated_plate_follows_the_cold_loop`, `the_mounted_adaptive_loop_honours_its_cap_stays_off_and_cancels_cleanly`) fault when they overlap and pass alone and in the crate run with `--test-threads=1` (57 of 57). It does not touch receiving, cancellation or the mesh size verbs and was not changed here.

## Files

Framework: `🌱️value/🛬️decode/🦀️.rs` (`custody`, `hold_custody`, `checkpoint`), `🌱️value/🛬️decode/🧳️owned/🌳️value/🦀️.rs` (`NativeReceiveSlot::advance`, `advance_turn`), the four `NativeDecodeControl` constructors (`🎟️work`, `🏭️construction`, `🏭️construction/📦️effect/🧳️frame/🔭️observer`, `🧬️child`), `🚪️io/⏱️control/🛫️snapshot/🦀️.rs` (`submit_frame` settles).
2D: `🧪️tests/native-tests.rs` (grants).
3D: `add-mesh-size`, `patch-mesh-size` commands and their unit tests, `remove-mesh-size` and `remove-selection` unit tests, mesh panel unit test, declared-verb law and example fixture, demo `🗣️.dsl.semio`.
