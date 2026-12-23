# 🧪️ Full Layout test run

`./layout-full.sh` builds and tests every package under the Layout plugin. First complete pass: 23 Dec 2026, in a clone whose Draw and Forms are the state of 01:32.

## Not compiled
| Package | Cause | Owner |
|---|---|---|
| `layout-engine-export-unit-tests` | no `Frame::Card` case | this ticket, fixed 12:31 |
| `layout-editor-transform-tests` | `handle_intent_frame` got an origin argument | this ticket, fixed 12:31 |
| `layout-editor` (lib tests) | `🧪️tests/🚧️declared-action-law/🦀️.rs` is declared but missing | other worker |
| `layout-page-drawing` | `DrawingChildShapeCommand` does not exist in Draw; no dependents | other worker |
| `original-body` | `LayoutSnapshot` lacks `OriginalArtifactPackReceiving`; no dependents | other worker |

## Failed
| Package | Cause | Owner |
|---|---|---|
| `layout` contract test | fixture wrote `12`, the framework writes `12.0` | this ticket, fixture fixed |
| `layout-clipboard-job` 11 of 25 | budgets and native failure retirement; no dependents, the editor uses `layout-clipboard` | other worker |

## Follow-up: card editor's packages (23 Dec 2026, 14:00)

| Package | Passed | Failed |
|---|---|---|
| `layout` (contract) | 5 | 0 |
| `layout-editor-tests` | 61 | 0 |
| `layout-editor-transform-tests` | 21 | 0 |
| `layout-engine-export-primitives` | 17 | 0 |
| `layout-engine-export-unit-tests` | 53 | 1 |
| `layout-export-sources` | 15 | 0 |
| `layout-import-work` | 4 | 0 |
| `layout-viewer` | 14 | 0 |
| `layout-io-step-background-geometry` | 1 | 0 |

The clone used `frozen.overlay` for `📸️snapshot/🦀️.rs` (live has an unfinished `DslOwnedReceiving` derive).

### Causes
- Window scope fixture: `createPageDrawing` was not listed.
- Frame planning: not the link index. The fixture wrote bounds as `10`; the actual value is the float `10.0`.
- Asset source (tests, not production): the fixture caller's 65536-byte copy stock is cumulative and Source birth left 5504 bytes, less than one 5552-byte scan turn. The callers now have a stock for the whole scan. The cancel law expected 256 bytes after two work actions; binding, copying and hashing are three.
- JPEG: not the parser. `jpeg-stream.json` lacked `invalidSegments`, which its schema requires.
- Viewer (production bug, also in the editor): neither app implemented `mounted_job_prepare_snapshot_read`, so no render got the Store lease a Drawing needs. Both now do, when `LayoutSnapshot::references_drawing`. The test also read the scene without its lanes.
- STEP background geometry: wrong fixture path.
- Export fidelity: wrong fixture path, so none of the six laws had run.

### Open
- `glyph_preparation_checkpoint_replays_and_cancels_with_funded_retirement`: with turns of one work unit, text planning never advances (`active` stays true, the unit is unspent before `advance_one_in`, and no progress follows). Eight units pass. The likely cause is that `advance_one_batch` spends the unit before a step that needs one itself. The test is unchanged: funding it with more would hide this.
- Not tested: one render holding both a document background drawing and a page drawing (each takes the lease once per view).

## Second complete pass, 23 Dec 16:28
State: framework of 10:10, Draw and Forms of 01:32, Layout live with the overlay (see `APP-COPY.md`). **1174 passed, 13 failed.**
- 11 in `layout-clipboard-job` (other worker, no dependents).
- 2 of this ticket, one cause: drawing read stalls when a turn grants one work unit (`original_page_drawing_parent_fence_rejects_replacement`, `live_page_drawing_advances_under_turns_of_one_work_unit`).
- Not compiled: `layout-editor` lib tests (missing `declared-action-law`), `layout-page-drawing`, `original-body` (all other workers).

## One-unit turns and Drawing renders (23 Dec 2026, evening)

Filtered runs in the clone (framework 10:10, Draw 01:32, live Layout): `layout-engine` `drawing` 4/0, `layout-engine-export-unit-tests` `glyph_preparation drawing` 8/0, `layout-viewer` `drawing` 1/0, `layout-editor-tests` `drawing` 4/0.

- Glyph law, confirmed and fixed: `advance_one_batch` spent the turn's only unit and then called `ready_one`, whose `admission_batch` needs a unit, so font and line admission returned `Pending` forever. The batch now charges after the step, and only when the step charged nothing. The law is unchanged.
- Same pattern fixed in the image decoder birth (`record_native_step`) and in `OriginalPageDrawingSource` (it paid before its own inner steps; it now charges after).
- Live composition charged a second unit after an effect had already charged one, which a one-unit turn refuses as a fault.
- Drawing admission is not divisible: the framework preparation needs up to about a hundred units in one action and otherwise returns without progress. The planner and composition now state it (`next_work_demand`, `LayoutRenderWork::work_demand`); the engine law funds each turn with exactly that. Production turns hold the tool's fuel, not one unit.
- New: `🧫️fixtures/🖍️drawing-render` (a page drawing, and a document background drawing under it), asserted in the viewer and in the editor's Blueprint and Preview windows. Both pass: nothing starves or is dropped.

### Open
- `OriginalPageDrawingSource` still cannot run under one-unit turns: staging, qualification and source binding are framework steps with their own quotes ("projected source binding was granted less original work than its quote"), and Layout cannot state all of them.
- `page-drawing-source.rs` is compiled by no package and no longer builds against the registry retirement; left as it was.
