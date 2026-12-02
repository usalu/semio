# Xlsx grid clipboard (copy / cut / paste)

## Design
- Selection domain `cells` (granularity `cell`), ids `Sheet!B2` (split at the last `!`, so worksheet names may contain `!`). Declared on all three xlsx editors (base, transitional, strict) and bound to the grid window kind.
- `copy`: bounding rectangle of the selected ids on one worksheet (cross-sheet, malformed, empty or > 16 384 cells refused). Fragment `stdio.xlsx.clipboard.range`: `dsl_text` = TSV of displayed values (formula shows its cached value; fields with tab/newline/quote are quoted), `pack_bytes` = JSON packet `{sheet,row,column,cells}` with canonical source text (`=expr`, apostrophe-spelled literals) so a native paste is lossless.
- `cut`: copy plus clearing every occupied selected cell through the existing set-cell planner (unstyled cell removed, styled cell keeps formatting), one recalculation at the end.
- `paste`: native packet or outside TSV (`decode`), cells written top-left at the placement through `xlsx_set_cell_plan` on an evolving working snapshot (same type inference as typed entry; empty field clears), then `xlsx_with_recalculated_caches` once. Undo/redo/history are the ordinary mutation list.
- Placement: `[column, row, worksheet ordinal]` (default A1 of sheet 0); anchors TopLeft/TopRight/BottomLeft/BottomRight/Middle/Centroid translate by the block size; out-of-grid refused.
- New additive framework hook `ArtifactEditor::paste_placement(doc, interaction, placement)` (default identity), called by `EditorClipboardWork` before `paste_emit`; xlsx resolves a position-less paste to the top-left cell of the current `cells` selection.
- Relative reference shifting (`shift_formula`): on a native paste the formula text moves by (target - source origin); A1 refs shift, `$`-anchored parts stay, off-grid becomes `#REF!`; string literals, quoted sheet names and function names such as `LOG10(` are untouched. Outside TSV text is entered verbatim as typed. Not handled: whole-row/column refs (`A:A`, `1:1`), and cut+paste does not move-without-shifting like Excel.
- Sheet tree label: new `sheets` label "Sheets" / "Tabellenblätter" in the editor and viewer label sets, used instead of `ui::Label::default()`.

## Files
- `🧰️framework/.../📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs` (hook), `.../📋️clipboard/🦀️.rs` (call).
- xlsx base editor: `✏️editor/🦀️.rs` (trait overrides, `xlsx_set_cell_plan` split out of `xlsx_set_cell_emit_fields`, label, manifest), `✏️editor/📋️clipboard/🦀️.rs`, the `shift` module inside `✏️editor/📋️clipboard/🦀️.rs` (inlined by another agent to stay under the crate file budget), main window label, viewer label.
- `🧬️schema/🧬️mutations/🧮️recalculation/🦀️.rs`: `apply_checked` made public.
- transitional and strict `✏️editor/🦀️.rs`: same overrides delegating to the base module.
- Tests: `✏️editor/📋️clipboard/🧪️tests/🔬️unit/🦀️.rs`, fixture `…/🧫️fixtures/🔣️.json` (TSV cases, paste case, shift cases), mounted by a new integration target `📕️xlsx/🧪️tests/🔬️clipboard-laws/🦀️.rs` (`[[test]] clipboard_laws` in the root Cargo.toml). They live there because the base crate hit the 256 KiB source boundary (`process.source.boundary-exceeded`, 265 120 > 262 144) with them inside.
- Oracle script: `claude-xlsx-clipboard-openpyxl-oracle` is `clipboard-openpyxl-oracle.py` in this ticket folder (csv module for TSV, openpyxl Translator for shifting, openpyxl load for the saved paste).

## Foreign files fixed so the gate could run
- `…/🧱️base/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs`: another agent's `include_bytes!(concat!(...))` macro (source closure refuses generated paths, `source.generated-needs-compiler`) replaced by five literal `include_bytes!` arms.
- `📇️registry/🧬️contract/🦀️.rs`: `snapshot_edit_fault` added to the `editing` re-export list (xlsx editors, edited by another agent, call it).

## Not done: grid cell picks in the renderer
The grid is a `Component::Table` rendered by `TableView` in `📺️renderer/…/🗣️Interpreter/🧱️node-tree/🟦️.tsx`; its cells are text inputs with no pick binding, and neither `TableProps` nor `TableRowProps` carries a domain, granularity or per-cell id. Click, shift+click/drag, shift+arrows and `aria-selected` for cells therefore need a wire-contract extension (new `TableProps`/row fields in `🖱️ui/🧬️contract`, the typed wire codec `📦️wire/🧾️typed/🟦️.ts` and its JSON fixture, the kernel JSON projection, the schema projection, the wgpu panel records) plus the renderer change that dispatches `interactionSelect` (the tree path already does this through `dispatchTreePick`). I did not start this: it spans about a dozen files in the shared contract and cannot be verified here (gate cycles of 10 to 30 minutes, no browser session). Until it lands, selections reach the `cells` domain only through the `interactionSelect` verb.

## Test results
- Gate `repo run @semio-tech/stdio-xlsx-rs:test --lang=en`, runs 1-9 from this session: run 1 exit 1 (foreign `concat!` in `include_bytes!`), run 2 exit 1 (crate source boundary 265 120 > 262 144 bytes, fixed by moving the clipboard tests into the `clipboard_laws` integration target), run 4 exit 1 (`snapshot_edit_fault` not re-exported, foreign edit, fixed), runs 5-8 exit 137/130 (SIGKILL or stopped: concurrent identical gates evict each other). Run 9 was stopped by the coordinator's request.
- The coordinator's run (`native-history/quick7.log`) compiled everything and ran `clipboard_laws`: 29 of 30 tests run passed, 1 failed fail-fast: `pasted_text_infers_types_identically_to_typed_entry...` on the input `=A1+1` pasted into A1 (a circular reference has no cached value, my test expectation was wrong). The test file now uses `=1+1` (edited by another agent), so that case is fixed; the remaining clipboard tests had not run when the run was cancelled. No full green run exists yet.
- After the last run I re-read `clipboard/🦀️.rs` for compile errors and fixed one (ambiguous closure return type in `decode`); that fix is unbuilt.
- openpyxl oracle (`clipboard-openpyxl-oracle.py`): not run. It needs `pasted.xlsx` from the paste test (set `SEMIO_XLSX_CLIPBOARD_ORACLE_OUT` to a folder, then `.venv/bin/python clipboard-openpyxl-oracle.py <fixture.json> <folder>/pasted.xlsx`); the fixture shift cases were checked directly against openpyxl's Translator and all five agree.
