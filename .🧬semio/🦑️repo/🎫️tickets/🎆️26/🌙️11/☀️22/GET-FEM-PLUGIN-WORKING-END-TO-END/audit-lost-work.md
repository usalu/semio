# 🔎️ Lost-work audit (lane LS2)

Scope: dated notes (`2026-12-0x` / `2026-12-1x`) under 🌙️11 ticket folders. Primary: `☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/` (fem-*, browser-command-stall-residual, page-ingress, publication-batching, retire-*, maintenance-quote, click-*). Read-only; no git mutations; no ticket ops.
Tree = working tree under the repo root `/Users/ueli/Documents/semio/` (HEAD not checked for these rows; "tree" means present in the working tree only).

## Scope notes
- Dated-note counts under 🌙️11: ☀️10 194 (GET-NORM), ☀️13 2, ☀️22 264 (GET-FEM folder), ☀️26 72, ☀️29 59. Only the ☀️22 FEM folder is sampled here. The NORM, ☀️26 and ☀️29 folders are not audited.
- Search was done with `rg -F --no-ignore`. Whole-repo searches timed out at 120 s, so a few names were checked only under `🧰️framework` and `✏️s`.
- `coordination.md` and `audit-lost-work.md` did not exist in the GET-FEM folder before this run. Both were created here.

## RE-LANDED (lane FEM/FMB)

| # | Note | Claimed item | Status | Evidence |
|---|---|---|---|---|
| R1 | fem-inline-one-shot-2026-12-10 | `dispatch_inline_interaction_action` | RE-LANDED | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs:97` (call), `:129` (fn def) |
| R2 | fem-maintenance-quote-2026-12-10 / typing-before chaining | route-capture / typing-before chaining, 128 units per turn | RE-LANDED | `🧰️framework/.../🧷️command-routes/📥️staging/🚦️actions/🦀️.rs:14-15` (`TYPING_UNITS_PER_TURN=128`, `TYPED_UNITS_PER_TURN=128`), loops at `:137`, `:163`, `:197` |

## ABSENT / PARTIAL first

| # | Note | Claimed item | Status | Evidence |
|---|---|---|---|---|
| 1 | fem-maintenance-quote-2026-12-10 | `drive_runtime_typed_command` chains up to 128 admission units per turn | ABSENT | `🧵️instance/📨️dispatch/📥️staging/🏃️runtime-command/🦀️.rs:23-34`: single pass, no loop, no `128` |
| 2 | fem-maintenance-quote-2026-12-10 | `handle_command` / `handle_command_frame` bounded chain around route capture | ABSENT | `🧵️instance/🔌️plugin-app-impl/🦀️.rs:636-660`: single call per turn, no loop |
| 3 | fem-retire-coalescing-2026-12-10 | `coalesce_cold` | ABSENT | 0 hits in tree |
| 4 | browser-command-stall-residual-2026-12-06 | `FOLLOW_WRITER_PATIENCE_UNITS` | ABSENT | 0 hits in tree |
| 5 | fem-publication-batching-2026-12-10 | `DIGEST_RUN_STEPS` | ABSENT | 0 hits in tree |
| 6 | fem-retire-leaf-2026-12-10 | `#[retire_owned(leaf)]` / `retire_leaf` derive | ABSENT | no `retire_owned(leaf)` attribute under `🧰️framework/🔨️modules/🌱️value`; `retire_owned` hits there are trait methods only (e.g. `📸️snapshot/👁️read/🔗️source/🧪️tests/🦀️.rs:13`). Derive directory not located |
| 7 | fem-retire-leaf-2026-12-10 | law `a_leaf_owner_retires_in_one_paid_step_with_exact_heap_accounting_while_a_chained_owner_walks_its_fields` | ABSENT | 0 hits under `🧰️framework` and `✏️s` |
| 8 | fem-retire-coalescing-2026-12-10 | law `cold_fields_retire_in_ceil_bounded_advances_with_exact_heap_accounting_and_a_warm_field_is_never_over_funded` | ABSENT | 0 hits under `🧰️framework` and `✏️s` |
| 9 | fem-page-ingress-copies-2026-12-10 / fem-click-copies-and-intake-2026-12-10 | law `a_select_command_page_copies_a_bounded_number_of_bytes_independent_of_the_catalog` | ABSENT | 0 hits under `🧰️framework` and `✏️s` |
| 10 | fem-retire-coalescing-2026-12-10 | `COLD_RUN_STEPS = 32` | PARTIAL | constant present, value drift: `🧰️framework/🔨️modules/🌱️value/♻️retirement/🧱️record/🦀️.rs:9` is `16`, note says 32 |
| 11 | fem-retire-coalescing-2026-12-10 | `pair_cold_run` | PRESENT | `🧰️framework/🔨️modules/🌱️value/♻️retirement/🦀️.rs:276` (1 file; note also names `Deferred::retire_cold_run`) |

## PRESENT (tree)

| # | Note | Claimed item | Status | Evidence |
|---|---|---|---|---|
| 12 | fem-inline-one-shot-2026-12-10 | `INTERACTION_ACTION_IDS` | PRESENT | `🧰️framework/🔨️modules/🛂️manifest/🕹️actions/🕹️interaction-verbs/🦀️.rs` (23 hits total) |
| 13 | fem-inline-one-shot-2026-12-10 | `run_bounded_one_shot`, `PendingBoundedEmission` | PRESENT | `🧰️framework/.../📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs:423,456`; `🎮️command/📥️admission/🦀️.rs:243` |
| 14 | fem-inline-one-shot-2026-12-10 | `ArtifactBoundedOneShotInputs` | PRESENT | `🧰️framework/.../📜️declaration/👷️job/🧾️bounded-proof-and-factory-registry/🦀️.rs:8` |
| 15 | fem-inline-one-shot-2026-12-10 | `capture_window_config_authority` | PRESENT | `🧰️framework/.../⌨️typed-command/🦀️.rs` (1 hit) |
| 16 | fem-inline-one-shot-2026-12-10 | `FEM3D_ONE_SHOT_TOOL_IDS`, `fem3d_retained_reduce` | PRESENT | `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/.../✏️editor/🗃️retained-commands/🦀️.rs` |
| 17 | fem-inline-one-shot-2026-12-10 | `FEM2D_ONE_SHOT_TOOL_IDS` | PRESENT | `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/.../✏️editor/` (1 hit) |
| 18 | fem-inline-one-shot-2026-12-10 | law `an_interaction_verb_answers_in_its_dispatch_turn_without_a_job` | PRESENT | `✏️s/.../◻️2d/.../✏️editor/🧪️tests/⏱️command-cost/🦀️.rs` (also 3D) |
| 19 | fem-inline-one-shot-2026-12-10 | law `a_one_shot_edit_publishes_under_a_continuation_identity_without_a_caller_loan` | PRESENT | `✏️s/.../◻️2d/.../🧪️tests/⏱️command-cost/🦀️.rs` |
| 20 | fem-inline-one-shot-2026-12-10 | `INLINE_INTERACTION_MAX_DECODED_ITEMS` | PRESENT | `🧰️framework/.../🕹️interaction/🧭️topology/🦀️.rs`, `.../🧷️command-routes/.../🧊️reserved-routes/` |
| 21 | fem-dead-interaction-jobs-2026-12-10 | `framework_reserved_route_job` | PRESENT | `🧰️framework/.../🔌️plugin/👷️job/🏛️reserved/🦀️.rs` |
| 22 | fem-dead-interaction-jobs-2026-12-10 | `FrameworkSetHistoryCommandFilterJob` | PARTIAL | only in `🧰️framework/🔨️modules/🧵️job/🧪️tests/🧫️fixtures/⚖️shared-framework-action-routes-law.json` (4 files, no Rust definition hit) |
| 23 | fem-retire-coalescing-2026-12-10 | `retire_cold_run`, `chain_work_ceiling`, `COLD_RELEASE_CEILING_BYTES`, `field_birth_demand` | PRESENT | `🌱️value/♻️retirement/🦀️.rs`, `🛤️frontier/🦀️.rs`, `🧱️record/🦀️.rs` |
| 24 | fem-retire-leaf-2026-12-10 | `leaf_birth_bytes` | PRESENT | `🧰️framework/🔨️modules/🧵️job/⏱️context/🪪️binding/🦀️.rs` (10 hits in tree, note names it under `🌱️value`) |
| 25 | fem-ordered-map-retire-panic-2026-12-11 | `is_window_projection_of`, `is_panel_projection_of` | PRESENT | `🧰️framework/🔨️modules/🛂️manifest/🖼️view-model/🦀️.rs` (both names) |
| 26 | fem-camera-latency-2026-12-09 | `CAMERA_SYNC_DEBOUNCE_MS = 800` | PRESENT | `🧰️framework/.../📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🟢️shared/🟦️.tsx:5` (value 800 matches note) |
| 27 | fem-selection-overlay-2026-12-10 | `CANVAS2D_SCENE_LANE_OVERLAY` | PRESENT | `🧰️framework/🔨️modules/🖱️ui/🎬️scene/📦️packages/🦀️rust/🦀️.rs` (3 hits) |
| 28 | fem-selection-overlay-2026-12-10 | `overlay_layers_json` | PRESENT | 28 hits, incl. `✏️s/.../✏️editor/🎭️modes/✏️edit/` |
| 29 | fem-selection-overlay-2026-12-10 | `FEM3D_RETAINED_PUBLICATION_CONTRACTS` | PRESENT | `✏️s/.../🧊️3d/.../✏️editor/🦀️.rs` |
| 30 | fem-click-single-command-2026-12-11 | `createGestureSampleLaneV1` | PRESENT | `🧰️framework/.../📺️renderer/🧑‍🎨engine/🧪️tests/🎯️input-ledger/🟦️.ts` (overflow `"newest"` option not verified) |
| 31 | fem-tree-and-playback-latency-2026-12-11 | `FemPlaybackClock` | PRESENT | struct found under `✏️s/.../◻️2d/.../🪟️windows/📊️results/🫧️transient/` |
| 32 | fem-maintenance-quote-2026-12-10 | `SET_CAMERA_CEILING`, `DOCUMENT_EDIT_CEILING` | PRESENT | `✏️s/.../◻️2d/.../🧪️tests/⏱️command-cost/🦀️.rs`, same file in 3D |
| 33 | fem-publication-batching-2026-12-10 | `ITEM_CLOSE_RUN_STEPS`, `advance_apply_batch` | PRESENT | `🧰️framework/.../🏪️store/⚙️engine/🧳️bundle/🦀️.rs` (`ITEM_CLOSE_RUN_STEPS`); `advance_apply_batch` 32 hits, bundle path not confirmed |

## Not audited
- Other 🌙️11 folders with dated notes (`☀️10` GET-NORM 194, `☀️13`, `☀️26` 72, `☀️29` 59) are not sampled.
- The 264 dated notes in the GET-FEM folder are covered only by the identifiers above. Notes with no backticked code claims were skipped.
- `ckp.commit-noop` fix in `matrix-v3/checks-core.mjs` and `pack-json` re-export dependency were not checked.
- HEAD was not checked for any row. Rows are tree-only.

## Summary
- Re-landed as claimed: 2 (`dispatch_inline_interaction_action`; typing-before/route chaining at 128 units).
- ABSENT: 9 (drive_runtime 128-chain; handle_command chain; `coalesce_cold`; `FOLLOW_WRITER_PATIENCE_UNITS`; `DIGEST_RUN_STEPS`; `retire_owned(leaf)`; three named laws).
- PARTIAL: 2 (`COLD_RUN_STEPS` 16 vs claimed 32; `FrameworkSetHistoryCommandFilterJob` fixture-only).
- PRESENT: 22.
- Claims counted: 33 (cap 40). Absent first.
