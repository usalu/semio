# Integration 6: integration-5 plus pictures and charts, 2026-12-22

Stage `Z/integration-6` (`tree/`, `base/`, `stage.json`). Not landed. `Z/integration-5` and the feature stages were not edited.
**No Cargo, no compile, no `tsc`, no DOM test, no browser.** 48 files differ from integration-5, 21 of them new.
`B` = XLSX base subset, `E` = `B/✏️editor`, `MU` = `B/🧬️schema/🧬️mutations`, `CG` = the React renderer's `🗣️Interpreter/🧮️cell-grid`.

## Merge

`Z/drawings` three-way against `drawings/base`; conflicts only in the editor (6) and viewer (2) main windows. `registration.md` applied:
section 0 needed no line (`semio_plugin::app` globs the table kit), sections 1-5, Strict and Transitional. Section 6: no manifest lists
commands, nothing to add. 4d: the ten ids are not added to `bounded_native_editing_editor!` (own factory). Binary tag 41
(`set-sheet-drawing`), command opcode 19 (`Drawing`).

## Open questions, from the source

| Question | Answer |
|---|---|
| `commit` binding on a table | Holds. The contract has no per-component trigger list; the table has 6 of 32 bindings; the grid view dispatches it itself. |
| File picker from a job | Holds. Effects need no publication lane (`typed_operation_unit`), the host handles `requestFileOpen`, and the SDK's `ImportStaging` reassembles the 32 KiB chunks before the action runs (3 MB fits its 4 MiB). |
| Figure layer ARIA | Did not hold, fixed: the layer is now a sibling of the `grid`, over its scroll viewport (`CG/🖼️view`, `CG/🗽️figure-layer`). It follows scroll and size, forwards the wheel and scrolls a keyboard-focused figure into view. |
| Picture kept on save, undo, other user | Did not hold for SVG: it was stored as a binary part, which `validate_authority` refuses (workbook unsaveable). Now parsed into an XML part. Also: an existing `Default` content type of the extension is reused. Undo and replay: by reading only, see doubts. |

## Other defects fixed

1. `MU/🖼️set-sheet-drawing` had no `🔣️.json` and no `🧬️schema/🔣️.json`; `dsl::MutationLeaf` cannot compile without them. Added.
2. `SetSheetDrawing` derived `Default`, which `XlsxWorksheetAddress` does not implement. Removed.
3. The grid ended at the used cells plus margin (viewer: at the used cells), so objects further out could not be reached. Extent now
   includes the anchors (`figures::reach`).
4. A protected sheet with locked objects still offered drag and keys and then refused. The layer is now read-only there.
5. Variant moved to the end of `XlsxMutation`; kind sample added to the mutation law; proto, GraphQL, TypeScript, JSON, text codec and
   grammar, oracle manifest written.

## Connected

| Topic | State (by reading) |
|---|---|
| Protection | `sheet` and `objects` both set: every write refused (en/de), layer read-only. |
| One undo step | One `Emit` per action; "Apply" may carry two mutations in it. Cut and paste never carries objects. |
| Insert and delete rows and columns | Already done by the structure lane (`line-edit/parts.rs`: anchors, `editAs`, chart series). Renames and moved cells reach chart references through reference places. |
| Hidden, resized, zoom, frozen | Anchors are cell-based; the layer places them from the grid's line offsets; panes are clipped per frozen quadrant. |
| Sort, filter, copy | Nothing touches anchors; a filter that hides rows shrinks a two-cell object, as in Excel. The clipboard does not read drawings. |

## Checks

rustfmt parses the 28 changed `.rs`; the 8 changed `.ts`/`.tsx` transpile; changed JSON parses; `figures.test.ts` 14 pass; the drawing oracle
(openpyxl: 5 charts, 1 picture) and the figures oracle (10 charts, 3 anchors) pass. New laws, unrun: SVG save and reopen, grid reach.

## Remaining doubts

| Where | Doubt |
|---|---|
| `MU/🖼️drawings/chart.rs` | Not reviewed (346 new lines). |
| `MU/🖼️drawings/🦀️.rs` `plan`, `Change::diff` | Types checked by reading. Owner insertion positions assume name-ordered relationship rows. Anchors have no identity key in `node_diff`; deleting a middle object relies on a positional child diff. The undo law in `drawings` tests is the proof still missing. |
| Store, replay | A 3 MB picture travels in one mutation; a delete's inverse holds its bytes as JSON numbers (about four times). Replay grants are 1 MiB per step (`ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES`): run undo and a second client with a large picture before trusting it. |
| SVG in Excel | Written as a plain `blip` without raster fallback (no rasteriser); whether Excel shows it is untested. |
| `E/🖼️drawings/job.rs` | A copy of the rules job; compiles exactly if that one does. The displayed sheet ignores a pinned window config, like the rules job. |
| `E/🖼️drawings/view.rs:13` | The panel lists 12 objects; others are reached in the grid. |
| File picker | The file input is clicked after an asynchronous job; Safari may refuse without a fresh user gesture (same route as other plugins). |
| `CG/🗽️figure-layer` | No DOM test or browser run; layering against dragged guides and pop-ups, CSS zoom and clip paths untested. |

## Targets

Those of integration-5.md and slice-drawings.md (`cargo test -p semio-s-artifact-stdio-xlsx-base --lib drawings`, `mutation_laws`;
`-p semio-plugin-window-kits-rich`; React tests and typecheck).
