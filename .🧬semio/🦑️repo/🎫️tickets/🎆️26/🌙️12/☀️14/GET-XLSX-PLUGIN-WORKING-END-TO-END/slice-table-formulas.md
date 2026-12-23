# Structured references, calculated columns, typed entry (stage `table-formulas`)

2026-12-22. Staged, not landed: `/private/tmp/claude-501/s/738254330466/scratchpad/table-formulas` (`tree/`, `registration.md`). The stage sits in a session scratchpad, so land or copy it before a cleanup. **No Rust was compiled or run.** It does not compile until `registration.md` is applied on top of `Z/integration-2` and `Z/styles-2`.

`B` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base`, `R` = the React renderer's `🧱️elements`.

## Structured references

| Part | Behaviour | Where |
| --- | --- | --- |
| Reading and spelling | `T[Col]`, `T[[#Headers],[Col]]`, `#All #Data #Headers #Totals #This Row`, column ranges, `@` forms, `'` escapes, bare table names; file form `T[[#This Row],[Col]]` against entry form `[@Col]`; German `#Alle #Daten #Kopfzeilen #Ergebnisse #Diese Zeile` with `;` | `B/🧬️schema/🗣️vocabulary/🧮️formula/🗂️structured` |
| Calculation | Formula text is lowered to absolute A1 areas before parsing (cells, names, spills, arrays, `INDIRECT`, iteration), so dependencies follow. A formula whose lowered areas moved is not treated as unchanged | `B/🧬️schema/🧮️calculation`, `recalculation` |
| Entry | Typed references are stored in the file form; unknown table or column refuses the entry (en/de) | `B/✏️editor/🗂️table-formulas` |
| Display | Formula drafts show `[@Col]`, unqualified columns inside the table, German item names (registration step 7) | same |
| Completion | Table names, column names and item names in formula fields, fetched once per field through the query `xlsx.formula-names.v1` | `R/🗣️Interpreter/✍️input-views`, `draft-query.ts` |
| Rename | New mutation `rename-table` and command `table-rename` (palette); column rename now rewrites by token in cells, rules, names and table parts | `MU/🪧️rename-table`, `data-region/table-references.rs` |
| Resize, delete, convert | Removed columns become `#REF!` (ranges shrink); column deletion no longer refused; convert-to-range first runs `convert-table-references` (A1 areas) | `table.rs`, `line-edit` |
| Calculated columns | A formula typed into an empty column, or over a calculated column whose formula the cell still followed, fills the column (`set-calculated-column`, one mutation, same gesture). Rows gained by typing, resizing or inserting are filled | same |

## Typed entry

| Typed | Stored format |
| --- | --- |
| `24.12.2026` (de), `12/24/2026` (en) | `dd\.mm\.yyyy`, `m/d/yyyy` |
| ISO `2026-12-24`, named months | `yyyy\-mm\-dd`, `d\-mmm\-yy` |
| `14:30`, `2:30 PM` (en), `36:00`, date and time | `h:mm`, `h:mm AM/PM`, `[h]:mm:ss`, `<date> h:mm` |
| `15 %`, `-2.5%` | `0%`, `0.00%` |
| `1.234,50 €`, `$1,234.50`, `($5)` | `#,##0.00 "€"`, `"$"#,##0.00`, `"$"#,##0` |
| `1,234,567`, `1.234,5` | `#,##0`, `#,##0.00` |
| `0 1/2`, `-2 3/16` | `# ?/?`, `# ??/??` |

- Text: `1/2`, `24.12.`, impossible dates, foreign notation, no locale.
- A text-formatted cell (also by row or column) keeps the typed text; `'` forces text; an unchanged existing text stays text.
- The format is applied only over General, through `set-cell-formats`, in the same undo step. 1904 workbooks are offset.
- `from_action` has the locale and the reducer does not, so the command value carries `U+001F`-separated canonical value, format, date flag and typed text. Editor laws that assert the command value of a localized number will see this form.

## Decisions not verified against Excel

- Calculated column trigger and exception rules: Microsoft's page only says a formula fills the column and edits expand. The rules above are product knowledge. Cells cleared on purpose inside a calculated column are refilled when the table grows.
- Explicit date codes instead of built-in id 14, because the current display renders id 14 as `mm-dd-yy` in every language.
- German item names come from German third-party sources (fasteasy.at, Giessen university script); Microsoft's German page keeps the English names. One blog says `#Summen`; not used.

## Not built

- Paste, CSV import and find-and-replace do not recognize typed values or fill calculated columns.
- Typing a number into a percent-formatted cell does not divide by 100.
- The draft preview does not evaluate structured references.
- A line edit's own cache pass has no table shapes; table formulas are recalculated by the appended follow-ups.
- On a protected sheet a typed date is stored without its format.
- No rename field in the table panel (command palette only). The native (wgpu) shell has no name completion.

## Files shared with other stages

All started from `Z/integration-2` (identical in `Z/integration-3` at the time of writing): `calculation/{🦀️.rs,environment.rs,dependency-chain.rs,📋️array-calculation/🦀️.rs}`, `mutations/{🧮️recalculation/🦀️.rs,📐️line-edit/{🦀️.rs,parts.rs},🗃️data-region/table.rs}`, `✏️editor/{automatic-spill.rs,🎮️commands/{lines.rs,data-actions.rs},🗃️data/{tables.rs,job.rs,view.rs}}`, `R/…/✍️input-views/🟦️.tsx`, `draft-query.ts`. From live: `vocabulary/🧮️formula/🦀️.rs`, `calculation/📍️reference/🦀️.rs`, `formula-completion.ts` and its test, `control-port`, `interpreter-context`. Registration-only: editor roots, command crate, mutation root and mirrors, edit-rules, grid main window (styles-2).

Land with `--rebase`; `stage.json` bases are the live hashes. The `R` files other than `input-views` are also live files other stages may touch.

## Checked

- Python oracles (run): `🗂️structured/🧪️tests/🐍️oracle.py` (openpyxl, 18 documented areas), `🔢️typed-entry/🧪️tests/🐍️oracle.py` (openpyxl serials, 24 values; days before March 1900 not compared), `🗂️table-formulas/🧪️tests/🐍️oracle.py` (pandas).
- `formula-completion.test.ts` on the staged copy: 12 pass.
- Bun parses the four changed TS/TSX files. `rustfmt` reports no syntax error in the staged `.rs`. Longest repo path 180 characters.

## Unverified

- All Rust: types, borrows, lints, every Rust law.
- TypeScript types; no DOM or browser run. That the host forwards the new query capability without a manifest entry. That the command palette asks for the new table name.
- Recalculation and spill behaviour with table references end to end.
- Cost: `shapes()` and, on typed entry, snapshot clones run per gesture; the style sheet is parsed per typed entry.
- Binary tags 50-52 against stages still being written.

## Cargo targets

Manifest `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.toml`, after registration.

| Package | Targets |
| --- | --- |
| `semio-s-artifact-stdio-xlsx-base-vocabulary` | `--lib structured` |
| `semio-s-artifact-stdio-xlsx-base-calculation` | `--test calculation_laws`, `--test array_calculation_laws`, `--test formula_semantics_laws`, `--lib` |
| `semio-s-artifact-stdio-xlsx-base-mutations` | `--lib` |
| `semio-s-artifact-stdio-xlsx-base-commands` | `--lib` |
| `semio-s-artifact-stdio-xlsx-base` | `--lib table_formulas`, `--lib typed_entry`, `--lib`, `--test editor_laws`, `--test mutation_laws`, `--test formula_mutation_laws`, `--test mounted_store` |
| `semio-s-artifact-stdio-xlsx-strict`, `-transitional` | `cargo check` |

Also the renderer typecheck and `bun test` on `formula-completion.test.ts`, `formula-signature.test.ts`, `draft-query.test.ts`.
