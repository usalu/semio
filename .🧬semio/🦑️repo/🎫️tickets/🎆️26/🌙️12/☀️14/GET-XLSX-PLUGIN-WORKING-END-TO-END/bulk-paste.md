# XLSX bulk paste, cut and clear

2026-12-22. Static reading only: no Cargo, no compile, live tree unchanged (except this file).

## Decision

Finish it. The stage is `/private/tmp/claude-501/s/738254330466/scratchpad/bulk-paste` (15 files).

This is not new design work. A complete implementation existed and was reported green, the four hard parts (diff, inverse, planner, leaf schemas) are still in the tree, and the missing part is wiring. Removing would delete about 1,000 lines of leaf and diff code and keep the per-cell cost.

## What it changes for a user

| Topic | Per cell (today) | Bulk | Basis |
|---|---|---|---|
| Speed, 512 vacant cells | 5.10 s | 139.5 ms (undo 31.5 ms, redo 53.5 ms) | `vacant-paste-batch.md`. Old measurement, the two runs used different build profiles and concurrent load. Not re-measured. |
| 16,384 cells | first probe fell back to per cell, no time recorded | 2.8 s vacant, 3.5 s occupied | same note |
| Why per cell is slow | each planned cell is applied to the whole snapshot before the next is planned (`apply_checked` in `write`) | one patch per 4,096 cells | code; the superlinear growth is inference |
| Undo granularity | one history edit | one history edit | notes say the Store folds the batch into one edit. So bulk does not change what one undo reverts. Inference from notes, not run. |
| Paste capacity | 16,384 (`MAX_CELLS`) | unchanged; 4,096 per mutation | code |
| Concurrent editing | `SetCell` conflicts by cell path | bulk kinds conflict on the whole worksheet | code. This is a cost of bulk. |

## Why it is not wired

Evidence:

- `ReplaceCells`, `InsertCells`, `ClearCells` are absent from live `XlsxMutation`, the text codec and grammar, the JSON union, proto, GraphQL and TypeScript. No crate depends on `…-worksheet-cells`, although it is a workspace member.
- `P/🗑️generated/xlsx-coordinator-second-wave.tar.gz` (2026-12-11) holds a dispatch file, codec, oracle arms and clipboard planner with all three kinds wired.
- `P/🗑️generated/{pb,pjq,pi,piq,prc,par}` (2026-12-12) hold clipboard files that still plan `ClearCells`, `ReplaceCells`, `InsertCells`.
- `P/dense-cut-plan.md` records 8 clear laws, 46 clipboard laws and the mounted dense cut passing.
- The leaf directories and both unit test files entered history in `95907161be5b` (2026-12-17) without the wiring.
- `formula-paste.rs` and `dense-cut.rs` under `📋️clipboard/🧪️tests/🔬️unit` were mounted by no target. `mounted-store/dense_cut.rs` was not declared as a module. `mounted-store/formula_paste.rs` runs, but asserts only results, so it passes per cell.

Inference: shared files were overwritten by copies based on an older version between 2026-12-12 and 2026-12-17. New directories survived because nothing older existed to overwrite them. Who or when is not established.

The same loss appears wider than bulk. Compared with the 2026-12-11 copy, the live tree also lacks:

- `SetNumericCells` emission from the clipboard (the kind itself is wired)
- the `locale` argument of `copy` and `paste`, so pasted text is parsed with no locale
- rejection of text after a closing quote in `parse_tab_separated`
- `set-numeric-cells` in the mutate feature, the oracle dispatch, and proto, GraphQL and TypeScript

The five-argument `paste` in the old tests is the `locale` argument, not part of the bulk design.

## Stage content

- Dispatch: two mutation modules plus the `insert-cells` mount, three variants, conflict targets, `KINDS`.
- Text codec and grammar. The binary codec is generic. Tags 24, 25, 26 are already declared by the leaves and unused elsewhere.
- JSON union, proto, GraphQL, TypeScript, including the missing `set-numeric-cells` mirrors in the last three.
- Mutations `Cargo.toml` dependency and the plugin `Cargo.lock` line.
- Oracle manifest `kinds`.
- Clipboard: `AggregatePlan` (clear, numeric, replace, insert). Each needs at least two cells, so a single-cell paste keeps its cell-level conflict path. A refused chunk falls back to the per-cell planner.
- Tests: mounted `dense-cut.rs`, `formula-paste.rs` (dropped the locale argument) and mounted `dense_cut`; `cut` operation count 3 → 2; kind law arms; one new wire round-trip and inverse-sum law for the three kinds.

Inverse, diff and retained store: the inverses and diffs come with the leaves and `🪡️worksheet-cells`. No retained-store change: `SetNumericCells` has none either, and the old passing run used the cold path.

Fixtures: `formula-paste.json`, `dense-cut.json` and the paste workload fixture already exist. The third-party check is calamine in both unit and mounted tests.

## Checked

- `rustfmt` parses every staged Rust file (syntax only).
- Staged TypeScript passes `tsc --strict` on its own.
- Staged JSON parses.
- All 15 stage bases matched the live tree when this was written.

Not checked: Rust type check, any test, clippy, TOML validity by parser, `repo land check` (it would run Cargo). `🪡️worksheet-cells` has had no dependant in the live tree, so it may not compile against today's APIs.

## Verify

Workspace `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx`:

| Package | Target | Covers |
|---|---|---|
| `semio-s-artifact-stdio-xlsx-base-worksheet-cells` | `--lib` | clear planner laws |
| `semio-s-artifact-stdio-xlsx-base` | `--test mutation_laws` | enum, `KINDS`, wires, inverses |
| `semio-s-artifact-stdio-xlsx` | `--test clipboard_laws` | planner, `dense_cut`, `formula_paste` |
| `semio-s-artifact-stdio-xlsx-base` | `--test mounted_store` | registered cut and paste, history, reopen |
| `semio-s-artifact-stdio-xlsx-base` | `--test editor_laws` | regression |

Land with `repo land /private/tmp/claude-501/s/738254330466/scratchpad/bulk-paste` after the long XLSX run finishes. The scratchpad does not survive a reboot.

## Open after landing

- Mutate feature scenarios and oracle dispatch arms for `set-numeric-cells` and the three bulk kinds. The old rows carry worksheet revisions that may not match today's revision algorithm (the `insert-cell` row differs: `ecd99b57…` live, `f31ef230…` old), so they need regenerating, not copying. Any coverage gate demanding a scenario per manifest kind will fail until then, as it would already for `set-numeric-cells`.
- Re-measure the 512 and 16,384 cell timings. The notes also record a 16,384 shared-text case stalling on Store close and slow archive reopen.
- Audit the other losses listed above against the 2026-12-11 copy.

`P` = `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️20/COMPLETE-THE-WELL-KNOWN-XLSX-ARTIFACT-AND-EDITOR`

## 2026-12-22: locale-aware clipboard and strict TSV added to the same stage

Item 5 of [lost-work-audit.md](lost-work-audit.md). Same stage, `/private/tmp/claude-501/s/738254330466/scratchpad/bulk-paste`, now 22 files. Bulk behaviour is unchanged. Nothing compiled, live tree unchanged.

### Restores

- `copy`, `copy_active` and `paste` take the caller's locale again. German `1,5` pastes as a number and `WAHR` as a boolean; copied numbers use the German decimal comma. No locale keeps the invariant spelling. The native packet stays typed, and its decimals are unaffected.
- Base, strict and transitional editors pass `doc.ui_locale()`.
- The framework half had been lost too: `ArtifactView::ui_locale` / `with_ui_locale`, set from `request.ui_axes` in the reserved clipboard job (editor and viewer). Without it no locale reaches any editor.
- Strict TSV: text after a closing quote is refused.
- Laws: `editor_clipboard_uses_original_caller_locale` (fixture `localized-text.json`, calamine as third party) and `malformedTabSeparated` cases in the clipboard fixture and law.
- Parity check: [clipboard-tsv-parity.py](clipboard-tsv-parity.py) compares the production parser with Python's strict `csv.reader`.

### Left out

- The byte-budgeted `TabSeparatedCursor` / `TabSeparatedActions` and `paste_text_rows`: only the unmounted paid ingress used them.
- The draft classifier mentioned in `P/localized-clipboard.md`.

### Checked

- `rustfmt` parses the staged Rust files.
- `clipboard-tsv-parity.py --tree <stage>/tree --csv-only` with `.venv` Python: 10 accepted fixtures match, `csv.reader` refuses all 4 malformed ones. The Rust half of the script compiles a harness and was **not** run.
- All 22 stage bases matched the live tree.

### Verify (in addition to the table above)

| Where | Command or target | Covers |
|---|---|---|
| `semio-s-artifact-stdio-xlsx` | `--test clipboard_laws` | locale law, malformed TSV, 4- and 5-argument call sites |
| `semio-plugin-decl-views`, `semio-plugin-decl-surface` | `cargo check` | framework locale carrier |
| `semio-s-artifact-stdio-xlsx-strict`, `-transitional` | `cargo check` | editor call sites |
| ticket folder | `.venv/bin/python clipboard-tsv-parity.py` (add `--tree <stage>/tree` before landing) | Rust parser against `csv.reader` |

The law calls `paste_emit` directly, so the reserved job's two `with_ui_locale` lines have no native law. A browser copy and paste in a German session would cover them.

## 2026-12-22: first compile failed (11 errors); stage repaired, now 30 files, not compiled

Paths as above, plus `XS` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema`. Live tree unchanged; no Cargo run.

### Missing, and how it is restored

| Error | Cause | Fix in the stage |
|---|---|---|
| `validate_array_points` | `point-exclusion.rs` was not mounted and `ArrayGroupCursor` had lost `check_only` | mount and field restored in `🧮️array-groups/🦀️.rs` |
| `XLSX_NUMERIC_BATCH_MAX_CELLS`, `is_finite_numeric_lexeme` | gone from the vocabulary | restored in `🗣️vocabulary/🦀️.rs` with `XLSX_NUMERIC_LEXEME_MAX_BYTES` (the clipboard and the unmounted numeric-batch use them) |
| `namespace_scope_view` | the vocabulary no longer re-exports XML `namespaces`, which is unmounted | leaf code uses the vocabulary's `namespace_scope` |
| `immediate_text` | gone from XML | one inline `any` in `clear.rs` |
| `PositionedWorksheetChild<'a, 'scope>` | the live type owns its scope | one lifetime in `vacant.rs` |

### Found by reading, behind the compile errors

- **`XmlPatchView` had lost multiple insertions and removals per parent** (it refused with `mutation.apply.unsupported`). Every bulk kind computes its after-address through that view, so a clear of two rows would have been refused (per-cell fallback) and an insert of two cells in one row would have applied with an **empty inverse**. Restored from `W2` in `XS/🔺️diff/🌿️patch-view/🦀️.rs` (`SparseChildOrigins` is still live), with a law in `XS/🧪️tests/🔬️unit/patch-view.rs`.

### Read and found consistent

Leaf schemas and descriptors against the leaf structs, the enum's `KINDS`, conflict targets and the one kind-name match in the tests, no other exhaustive `XlsxMutation` match outside the stage, text codec, clipboard planner and its borrows, both profile editors, the framework locale carrier, `dense-cut.rs`, `formula-paste.rs`, `mounted-store/dense_cut.rs` against today's mounted helpers. All 30 bases match the live tree; every staged `.rs` passes `rustfmt` (syntax only).

### Overlap with another stage

`scratchpad/stage` holds `📜️declaration/👁️view/🔭️artifact-view/🦀️.rs` and `📜️declaration/📋️clipboard/🦀️.rs` with content identical to this stage. Whichever lands second sees a changed base (`repo land --rebase` should merge it cleanly).

### Verify additionally

`semio-s-artifact-stdio-xml` patch-view laws; `semio-s-artifact-stdio-xlsx-base-worksheet-cells --lib` (its `clear_removes_rows_and_restores_exactly` needs the patch-view restore).

### Doubts

- `SetNumericCells` is now emitted for two or more numeric overwrites, but its mounted plan (`🧭️canonical-edit/numeric-batch.rs`) scans all cells per item, computes one revision per changed cell and returns one `SetCell` inverse per cell. A large numeric paste may be slow or hit an inverse-row ceiling. The sparse planner `worksheet-cells/numeric.rs` compiles here but is called by nothing.
- `dense-cut.rs:16` asserts that the bulk clear equals two per-cell removals, including the emptied row 2. Not executed.
- Other workspaces (`✏️s`, `🌎️hub`, bridge and composition locks) gain the `…-worksheet-cells` edge when Cargo next resolves them; only the XLSX lock is staged, so a `--locked` build there would refuse.
