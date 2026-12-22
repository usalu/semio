# XLSX performance on large workbooks

2026-12-22. Static reading and a staged change: `/private/tmp/claude-501/s/738254330466/scratchpad/performance` (20 Rust files incl. the new law file, 1 manifest, 1 fixture). No Cargo, no compile, no timing. Every cost below is inferred from the code; no speed-up figure has been measured. Live tree unchanged except this file and `performance-benchmark.py`.

Paths: `B` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base`. Line numbers are of the effective source before this stage (`stage-full` copy where one exists).

Symbols: `C` cells of the edited sheet, `Ct` of the workbook, `R` rows, `K` cells per row, `S` shared strings, `F` formulas, `V` visible cells, `v` visible rows, `n` changed cells, `u` formula caches that change.

## Cost table

| Operation | Before | With this stage | What still depends on the whole workbook |
|---|---|---|---|
| Scroll (one window render) | `O(C + S)` with `S` string copies, plus `V·(R + K + index)` for revisions | `O(C + S)` without string copies, plus `v·R + V·K` | prepare, sheet revision, array groups |
| Typing one value, no formulas | several `O(C)` passes, then a snapshot clone, two full projections, two cell indexes | several `O(C)` passes; recalculation is one allocation-free scan | prepare, vacancy/array checks, apply clones the sheet tree |
| Typing one value, formulas | above, `F` parses up to `F·min(chain,128)`, and `u` follow-ups each `O(C)` with three allocations or more per cell | `F` parses once; follow-ups still `u·O(C)`, without the per-cell materialization | projection, index, clone, per-follow-up apply |
| Paste `n` numbers | `n·C` comparisons, `n` cell clones, `n` revisions (`n·R`), `n` inverse mutations | one sparse patch, `O(C + n log n)`, one inverse mutation | patch validation scan, apply clone |
| Paste `n` other cells | bulk kinds: `O(C)` per chunk of 4,096; refused chunk falls back to `n·O(C)` | unchanged | same |
| Recalculation | see typing with formulas | formula check linear | `project_workbook` twice or three times |
| Undo / redo | apply of the inverse clones the part tree, `O(C)`; per inverse mutation | unchanged per mutation; a numeric paste now has 1 inverse instead of `n` | tree clone |
| Open | unzip, parse every part, `O(bytes)` | unchanged | inherent |
| Save | clone OPC, serialize every XML part, deflate | unchanged | inherent without per-part reuse |

## Where small changes cost the whole workbook

| Place | file:line | Work | Stage |
|---|---|---|---|
| Name and attribute matching allocate two strings per test | `B/🧬️schema/🗣️vocabulary/🦀️.rs:165,172` | every scan | fixed |
| `namespace_scope` copies all bindings per element | same file, `:129`, used by `positioned_worksheet_children` `:408` | every scan | open |
| All shared strings copied per render and per edit | `B/🧬️schema/💡️inferences/📘️workbook/🦀️.rs:432` | `O(S)` | fixed (entries borrowed, text on use) |
| Every cell value parsed to validate, per render and edit | same file `:445` | `O(C)` | open |
| Sheet revision hashes all of `sheetData` per render and per vacancy | `B/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs:97`, `…/🧭️cell-address/🦀️.rs:971,980` | `O(C)` bytes | open |
| Array groups rescanned per render, edit, paste | main window `:99`, `B/✏️editor/🦀️.rs:630`, clipboard `:379` | `O(C)` | open |
| Each visible revision rehashes all row headers | `…/🧭️cell-address/🦀️.rs:1039` | `V·R` | fixed (`v·R`) |
| Each visible shared-string cell walks the table to its index | same file `:225,:251` | `V·S` | fixed (one scan) |
| Finding one cell's coordinates materializes every cell | `B/🧬️schema/💡️inferences/🧮️array-edit/🦀️.rs:13` | `3C` allocations per set/remove plan | fixed |
| Old value of a cell inventories all shared strings | `…/🧮️cell-nodes/🦀️.rs:95` | `O(S)` twice per set plan | fixed (only for `t="s"`) |
| Shared-formula cell projects all cells | `…/🧮️cell-nodes/🦀️.rs:98,156`, `B/🧬️schema/🧬️mutations/🧭️canonical-edit/🦀️.rs:884` | `O(C)` allocations | open |
| Structural plans build all cell refs | `canonical-edit/🦀️.rs:712,782,787,1083` | `O(C)`, `n·C` at `:787` (array replace) | open |
| Numeric batch planner | `canonical-edit/numeric-batch.rs` | `n·C` | fixed (sparse planner) |
| Recalculation without any formula | `B/🧬️schema/🧬️mutations/🧮️recalculation/🦀️.rs:38,113` | clone + 2 projections | fixed |
| Projection, defined names, indexes per edit with formulas | `recalculation/🦀️.rs:115-121,161`, `🧮️calculation/cursor.rs:30` | `O(Ct)` | open |
| Unchanged-cache check reparses precedents per formula | `B/🧬️schema/🧮️calculation/🦀️.rs:408-440` | up to `128·F` parses | fixed (memo) |
| Each cache follow-up is its own mutation | `recalculation/🦀️.rs:142,172` | `u·O(C)`, and the store plans and applies each again | open |
| Preview apply clones | `recalculation/🦀️.rs:38`, `B/✏️editor/📋️clipboard/🦀️.rs:315` | `O(Ct)` per preview | open |
| Apply rebuilds the edited part | `B/🧬️schema/🔺️diff/🦀️.rs:1382`, XML `🔺️diff/🦀️.rs:267` | `O(C)` node clones | open |

## What the stage changes

- Vocabulary: `element_matches`, `attribute_value` allocate nothing.
- `SharedStringTable` and `SharedStringSource` (the older accepted design, merged into the live structure; its trait signature is the one the unmounted `draft.rs` already expects).
- Visible-cell collector: keeps the hashed row context and one table scan. The revision byte stream is unchanged; `append_address_prefix` and `append_subtree` split the existing function.
- `cell_coordinate` replaces the whole-sheet materialization in `array_group_for_cell`.
- `SetNumericCells` uses `numeric_cell_patch`. Its inverse is one `SetNumericCells`. Behaviour difference: of duplicate physical cells the first is updated (as the viewport reads it) instead of refusing; a batch above 4,096 cells is refused.
- Recalculation returns early without formulas; formula-free base plus plain mutations skips even the preview clone.
- Unchanged-cache results are remembered for one calculation. A chain deeper than 128 that is in fact unchanged is now skipped instead of recomputed.

The older row-pruning design also changed the revision byte order (context before ordinal), which would make the row and cell contexts fully shareable (`R + V` instead of `v·R + V·K`). Not restored: it changes every revision, the resumable cursors and the conformance rows.

## Laws

`B/🧪️tests/🔬️performance/🦀️.rs`, fixture `B/🧪️tests/🧫️fixtures/⚡️performance/🔣️.json`, new target `performance_laws`. A counting allocator measures work (each cloned node or copied string is at least one allocation); no clock. Calamine is the independent reader for values and strings.

| Law | Fails when |
|---|---|
| name matching | any allocation |
| numeric batch, 3 of 10,000 cells | diff or inverse allocates once per cell or more, or inverse is not one batch |
| one typed value | plan allocates once per cell, or a formula-free recalculation allocates at all |
| viewport of 240 cells in 16,384 | prepare copies a string, rows are hashed more than once each, revisions differ from the uncached path |
| formula chain 32 to 128 | allocations grow 8 times or more (quadratic was about 16 times) |

None has run. The bounds come from reading the code; a failure on a bound is a finding, not proof of a wrong fixture.

## Benchmark

`performance-benchmark.py` (this folder) writes four workbooks with openpyxl (1M numbers, 1M strings, 100,000 formulas, a 100,000-link chain) and times openpyxl open and save. Run here at 50×8 only, to check the script.

```
.venv/bin/python -I <ticket>/performance-benchmark.py <dir>
XLSX_BENCHMARK_DIR=<dir> cargo test --release -p semio-s-artifact-stdio-xlsx-base --test performance_laws -- --ignored --nocapture
```

The Rust side times Calamine open, open, sheet revision, scroll prepare and window, typing (address, recalculate, inverse, apply), undo, a numeric paste and save, with allocation counts. Start smaller (`--rows 1000 --formulas 10000`): the per-follow-up cost of the chain workbook may make the 100,000 case run very long. The counting allocator adds a little to each time.

## Landing

After `stage-full` (needs its `worksheet-cells` dependency, restored point validation and constants). Six files are in both and were started from the `stage-full` copy, so land with `--rebase`:

- `B/🧬️schema/🗣️vocabulary/🦀️.rs`
- `B/🧬️schema/🧮️calculation/🦀️.rs`
- `B/✏️editor/🦀️.rs`
- `B/👁️viewer/🦀️.rs`
- `B/✏️editor/📋️clipboard/🦀️.rs`
- `B/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs` (unchanged here)

## Checked

- `rustfmt` parses every staged `.rs`; TOML and JSON parse; 20 live bases matched.
- Signatures and call sites of the changed functions were read in the source. Not type-checked.

## Verify

Manifest `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.toml`.

| Package | Targets |
|---|---|
| `semio-s-artifact-stdio-xlsx-base` | `performance_laws`, `mutation_laws`, `editor_laws`, `mounted_store`, `formula_mutation_laws`, `array_mutation_laws`, `canonical_save_laws`, `--lib` |
| `semio-s-artifact-stdio-xlsx` | `--test clipboard_laws` |
| `semio-s-artifact-stdio-xlsx-base-calculation` | `calculation_laws`, `array_calculation_laws`, `--lib` |
| `semio-s-artifact-stdio-xlsx-base-inferences`, `-model` | `--lib` |

## Remaining, by expected effect (inferred)

1. A derived cache per snapshot revision (extent, shared-formula masters, array groups, sheet revision, string entries). It removes the `O(C)` part of scrolling and typing. It needs a framework hook for artifact-derived state.
2. One bulk mutation for recalculated caches, so `u` follow-ups become one plan and one apply.
3. Apply in place (or structurally shared XML nodes) instead of rebuilding the part; also makes undo independent of size.
4. Incremental dependency index kept across edits instead of two projections and two maps.
5. Shared namespace scopes instead of a copy per element.
6. Recalculation progress and cancellation on the synchronous typing path (not traced here beyond noting it is synchronous).

## Second pass: derived index, bulk caches, row-local commit

Same stage, not compiled, nothing timed. Registration lines: `Z/performance/registration.md`.

### Design

- **Where derived data lives.** In the mounted instance, through the framework's existing domain-neutral hook `ArtifactInstanceOperationOwnerHandle::with_inference_session_cold` (the one BIM uses). No framework change. It is owned by the instance and retired with it, and holds at most 4 sheets and 4,096 row hashes each.
- **Staleness.** Keyed by the committed `canonical_base_revision` and the dialect controller. Any other value drops everything, so undo, redo, a peer's edit and a dialect switch rebuild. Views without a committed revision (provisional tool state, fixtures) build for one call. This trusts the framework's revision to name the content, as BIM does; I did not trace how the store computes it.
- **Contents.** Row number to child position, extent, shared-formula masters, array anchors, sheet revision address, shared-string positions, row hash prefixes. Styles are not held: the render resolves only visible ones and that does not grow with the sheet.
- **Bulk caches.** Reuse `ReplaceCells` (one mutation per sheet and 4,096 cells, one restoring inverse). No new kind, wire or grammar.
- **Row-local commit.** A diff that only edits rows of existing worksheets rebuilds and validates those rows and leaves the others in place. Anything else, including any validation doubt, takes the old path, which reports the refusal.

### Cost after registration

| Operation | Cost | Target | Why it stops there |
|---|---|---|---|
| Scroll, same revision, rows seen before | `O(V·K)` | `O(V)` | a cell revision covers the headers of its row by design |
| Scroll, rows not seen | `O(v·R + V·K)` | `O(V)` | each row hash covers all row headers, ordinal first |
| First window of a revision (after any edit) | `O(C + S)` | changed rows | see below |
| Typing | several `O(C)` passes, `O(Ct)` with formulas | changed + dependants | see below |
| Recalculated caches | 1 mutation and 1 inverse per sheet and 4,096 cells | met, except shared-formula groups, which stay one per cell | the bulk kind refuses them |
| Commit of a row edit (forward, undo, redo) | changed rows (`O(n·K)`) plus `R` moves on row insert or removal | met in the diff | the store's snapshot copy per revision, if any, is not traced |
| Open, save | `O(file)` | | inherent |

**Not reached, with the reason.**

- *Index updated by the change.* A render learns the new revision but not what lies between it and the old one. Recording the editor's own mutations (as BIM does) cannot be checked against a concurrent edit without reading the whole sheet, so it would risk stale cells. The missing piece is a framework call that gives a view the applied diffs from one revision to the next. With it, value edits could keep rows, strings and row hashes.
- *The sheet revision stays `O(C)`* even then: vacant cells carry a hash of all of `sheetData`. Only hierarchical revisions (row hashes combined) remove it, which changes every revision value and the conformance rows.
- *Typing.* Mutation planning receives only `&XlsxSnapshot`, also when the store calls it, so no instance state reaches it. A dependency index was therefore not built; recalculation still projects the workbook twice. Reaching the target needs the index to travel with the snapshot (a derived field kept by `XlsxDiff::apply`, excluded from equality and codecs, and invalidated by every retained apply path) or a planning context from the framework. Both are cross-cutting and unsafe to write without a compiler.
- *Full validation on other applies.* `validate_authority` projects the whole workbook (`B/🧬️schema/📸️snapshot/🦀️.rs:258`). Row edits now skip it; structural edits still pay it.

### What the other agents must call

Nothing keeps the index up to date, so nothing has to be called for it to stay correct: it is rebuilt whenever the committed revision changes. Z/grid must ask `with_sheet` / `SheetIndex::window` for cells instead of preparing the worksheet (registration.md, step 4), passing the committed revision or `None`, never a provisional one with a committed revision. Z/structure and Z/styles need no call; their diffs take the general apply path unless they only edit rows of one existing `sheetData`, in which case the row-local path applies them and validates the changed rows as worksheet cells. Z/formulas must hand recalculated scalar caches to `append_cache_updates` grouped by sheet, not emit `SetCell` itself. Any new reference from a row to another part (a style index that must exist, for instance) has to be added to `SheetContext::accepts` if the full validation starts to check it.

### Laws (`B/🧪️tests/🔬️performance/incremental.rs`)

| Law | Fails when |
|---|---|
| indexed window | revisions differ from the uncached address, rows are hashed again, or a second window allocates more on a doubled sheet |
| session | an edit, an undo or a dialect change is answered from the old index |
| row commit | an untouched row is reallocated, allocations grow from 200 to 800 rows, or the inverse does not restore |
| bulk caches | 200 dependants give more than one follow-up, or more than one inverse |

Targets unchanged from the list above (`performance_laws`, `formula_mutation_laws`, `editor_laws`, `mutation_laws`, `mounted_store`, `canonical_save_laws`). A test that expects one `SetCell` per recalculated cache where two or more change on one sheet now sees one `ReplaceCells`; I found none, but did not read every fixture. `ReplaceCells` also conflicts on the whole worksheet, where `SetCell` conflicts per cell.
