# PDF crate boundary

## Admission rule

`CRATE_HARD_BUDGET` (32 files, 262144 bytes, 4000 active lines, `🗺️plan/💰️budget`) is enforced by `admitCargoSourceBoundariesV1` before any compiler dispatch.
It walks every Rust source a crate's module tree reaches (`mod`, `#[path]`, `include!`) and counts `include_str!` / `include_bytes!` targets as embedded files.
Runtime `fixture_text!` / `fixture_bytes!` reads (`semio-framework-test-fixtures`, relative to the manifest directory) are not scanned and do not count.
The cfg is the compiler cfg of the unit, so `#[cfg(test)]` modules count in the `--tests` unit.

## Measure without compiling

`measure-pdf-crates.ts` calls the same `measureRustCrate` / `readRustSourceClosureV1` the carve planner uses.

- `bun measure-pdf-crates.ts all 40` lists every workspace crate of the PDF workspace (lib and test unit) by use of the budget.
- `bun measure-pdf-crates.ts <lib.rs> test|notest [list]` lists the files of one closure.

The measure uses the host cfg plus `feature="testkit"`; it over-counts small `cfg(test)` viewer files against the real admission (snapshot-value: 33 files measured, 14 admitted), so it is an upper bound.

## Violators found

| crate | measure before | cause |
| --- | --- | --- |
| `pdf-snapshot-value-tests` | 14 files, 316178 B (admission) | 237 KB `editor/tests/unit` law file |
| `inferences` | 33 files, 220548 B (admission) | ten viewer view-mode files carried with the I/O modules |
| `page-editor-tests` | 28 files, 285928 B (measure) | 22 `include_str!`/`include_bytes!` fixtures (91 KB) |
| `native-save` (test unit) | 25 files, 6.6 MB (measure) | `include_bytes!` of the 6.3 MB bachelor thesis, 60 KB more fixtures and the 48 KB original-save law |
| `io-export`, `editor-kit`, `editor-document`, `image-route`, `save-cause`, `page-editor-authoring-tests` | within budget | none |

## Splits

1. `pdf-snapshot-value-tests`: the `editor::pdf17::tests` law file moved out and split by topic into two test crates that mount the former crate's `standards` and `editor` exactly as `page-editor-tests` does.
   - `pdf17-open-route-tests` (34 laws) was split again, see the memory follow-up below.
   - `semio-s-artifact-stdio-pdf-pdf17-registered-edit-tests` (`✏️editor/🧪️tests/🔬️unit/📝️registered-edit`): registered drafts, page and authoring edits, fonts, images, picker, terminal publication, real-world round trips (28 laws).
   - The helpers (`ShardHost`, `open_registered_pdf*`, `OpenCost`, ...) are shared in `✏️editor/🧪️tests/🔬️unit/🧰️harness.rs`, included by both crates, so they stay in one place.
   - The mirror mount and the `editor::pdf17::tests` carve entry of `pdf-snapshot-value-tests` were removed. Fixture paths are unchanged because the new manifests sit at the same depth.
2. `inferences`: the viewer view-mode group (`viewer::pdf17`, `pdf17a`, `pdf17e` view modes and the `windows::main` of all seven subsets) became `semio-s-artifact-stdio-pdf-viewer-view-modes` at `🧱️base/👁️viewer/🎭️modes/👁️view/📦️packages/🦀️rust`. It depends only on `snapshot-2`, `plugin`, `ui-contract` and `ui-locale`. The five consumers (aggregate root, schema, graph-projection, snapshot-value, vt viewer) now import it directly; no re-export remains in `inferences`.
3. `page-editor-tests`: the 21 `include_str!` JSON laws and the font `include_bytes!` became runtime `fixture_text!` / `fixture_bytes!` reads relative to the manifest.
4. `native-save`: the 48 KB `original-save` law moved into `semio-s-artifact-stdio-pdf-native-save-original-tests` (`💾️native-save/🧪️tests/🔬️original-save`); the thesis is read at run time.

## Updated registrations

- PDF workspace `Cargo.toml` members, `📦️packages/🦀️rust/📜️script.ts` package list, root `📋️build-owners.json`.
- `acceptance.ts`: `rust` array gains `pdf17-open-route-tests`, `pdf17-registered-edit-tests`, `native-save-original-tests`; the `registered-page-draft` and `registered-png-import` gates run the same two tests in `pdf17-registered-edit-tests`.

## Results

Measured with `measure-pdf-crates.ts` after the splits (host cfg + `testkit`, upper bound; limit 32 files / 262144 B):

| crate | files | bytes |
| --- | --- | --- |
| `pdf-snapshot-value-tests` (test unit) | 32 measured (13 admitted before, one file fewer now) | 142493 |
| `inferences` (lib / test unit) | 17 / 27 | 163906 / 201476 |
| `viewer-view-modes` | 12 | 44506 |
| `pdf17-open-route-tests` | 3 | 152361 |
| `pdf17-registered-edit-tests` | 3 | 176623 |
| `page-editor-tests` | 6 | 194051 |
| `native-save` (lib and test unit) | 18 | 207875 |
| `native-save-original-tests` | 8 | 108156 |
| `io-export` (test unit) | 12 | 160942 |
| `editor-document` | 16 | 123938 |
| `editor-kit`, `image-route`, `save-cause`, `page-editor-authoring-tests` | 1-5 | at most 66841 |

Every gate crate is below 80 percent of both limits by this measure.

Structural verification (one `repo cargo --store=shared --configuration=prototype -- check --tests` over `pdf17-open-route-tests`, `pdf17-registered-edit-tests`, `page-editor-tests`, `native-save-original-tests`, `native-save`, `inferences`, `viewer-view-modes`, `pdf-snapshot-value-tests`): source admission passed for all, all compile, exit 0 (676 units).

Fixes the first compiles needed:

- both new `pdf17-*` crate roots: `extern crate semio_os_kernel as store;` (the old crate root defined that alias);
- both: dev-dependency `semio-framework` (the harness now calls `semio_framework::manifest`, after the dispatch adaptation by another agent);
- `native-save-original-tests`: re-export `graph`, and `PlanDecision`, `PdfNativeSaveProgram` and `PdfEmissionTurn` in `native-save/📤️producer.rs` became `pub` because the moved law drives them from outside the crate.

Test results (`pdf17-registered-edit-tests`, run before the harness adaptation):

| law | result |
| --- | --- |
| `registered_pdf_draft_publishes_once_refuses_stale_and_undoes_redoes` | fails, only `unknown action key 'set-page'` |
| `registered_pdf_page_edit_publishes_and_undoes_redoes` | fails, only unknown action key |
| `registered_pdf_png_picker_publishes_an_atomic_revision_guarded_image_edit` | fails, only `unknown action key 'insert-image'` / `insert-rectangle` |
| `missing_set_page_payload_is_rejected`, `explicit_nonzero_page_payload_is_preserved`, `editor_declares_the_main_window` | pass |

Cause: ticket 26/11/29/ARTIFACT-PANELS-HOLD-ONLY-THE-ARTIFACT-TREE moved the PDF 1.7 edit verbs, the PNG verbs and native-save export from actions to commands with unchanged ids; the harness and law dispatch helpers still dispatch actions. A probe in the old `pdf-snapshot-value-tests` and in the new crate built the identical editor definition (34 actions, 85 commands, no `insert-rectangle` action), so the failures are independent of the split. The probes were removed again.

Not yet run: the remaining laws of both `pdf17-*` crates, `page-editor-tests`, `native-save-original-tests` and `inferences` tests; the dispatching laws there are expected to fail on the same unknown action keys until the harness adaptation lands.

## Follow-up: open-route split for the link memory ceiling

The host memory warden cancelled the `pdf17-open-route-tests` test build (4205 MB peak, 4096 MB link ceiling). The crate is replaced by three topic crates under `✏️editor/🧪️tests/🔬️unit/`; test names are unchanged and `🧰️harness.rs` was not touched (another agent is adapting it).

| crate | dir | laws | source (measure) |
| --- | --- | --- | --- |
| `semio-s-artifact-stdio-pdf-pdf17-natural-route-tests` | `📄️natural-route` | 12 | 3 files, 115953 B |
| `semio-s-artifact-stdio-pdf-pdf17-media-in-tests` | `🎞️media-in` | 14 (incl. `media_in_of_the_bachelor_thesis_opens_edits_and_saves_incrementally`) | 3 files, 106116 B |
| `semio-s-artifact-stdio-pdf-pdf17-save-route-tests` | `💾️save-route` | 8 | 3 files, 115982 B |

Registrations updated: workspace members, `📜️script.ts`, `📋️build-owners.json`, and the `rust` array of `acceptance.ts` (no gate named the old crate). `repo limits` over the four test files reports nothing near a limit but predicts no compile memory for them (0 compile units), so it cannot confirm the saving.

Verification: one `check --tests` over the three new crates passed admission and compiled (exit 0, 801 units). The 4096 MB link peak itself was not measured. Each crate still includes the full 90 KB harness, which dominates its size; a lower peak needs the harness split by topic once the dispatch adaptation has landed. `pdf17-registered-edit-tests` (177 KB) carries the same risk.
