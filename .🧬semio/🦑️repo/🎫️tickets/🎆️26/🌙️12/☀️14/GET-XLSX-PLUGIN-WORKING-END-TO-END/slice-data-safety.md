# Slice 3: data safety

2026-12-22. Staged, not landed: `/private/tmp/claude-501/s/738254330466/scratchpad/data-safety` (30 files + `registration.md` + `reference-transform.md`). **No Rust was compiled or run.** The stage does not compile until `registration.md` is applied.

`B` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base`

## Built

| Part | Behaviour | Where |
| --- | --- | --- |
| Reference transform | One module for sheet rename/remove/move, line insert/delete and moved cells; interface in `reference-transform.md` (Z/structure already uses it) | `B/🧬️schema/🧮️calculation/📋️shared-formula/reference-transform.rs`, `B/🧬️schema/🧬️mutations/🧭️canonical-edit/reference-places.rs` |
| Rename, remove, move | Cell and array formulas, defined names, validation, conditional-format and table formulas, hyperlinks, chart series, pivot sources; undo restores them. Absorbs Z/fidelity's rename work and name validation | canonical-edit, recalculation |
| New mutation `set-reference-places` | Writes those elements back on undo of remove/move, and re-points them after cut and paste | `🔀️set-reference-places` |
| Table headers | Editing a header cell (typing, paste, cut) renames `tableColumn@name` and structured references; typing an empty, non-text or duplicate header is refused | `🧮️recalculation/table-headers.rs`, cell-rules |
| Formula entry | Full worksheet grammar, refusal with en/de message and position; German names, `;`, decimal comma, `WAHR`/`FALSCH`, error names, array separators; future functions stored with `_xlfn.`; shown localized again | `B/✏️editor/🔤️formula-entry` |
| Protection | Locked cells refused on typing, array entry, paste, cut and clear; `lockStructure` refuses add/rename/move/remove sheet | `B/✏️editor/🛡️cell-rules`, clipboard, workbook commands |
| Validation | whole, decimal, date, time, textLength, list (literal or range), custom; stop refuses with the file's title and message | cell-rules |
| Cut and paste | Pasting a cut whose source is still empty moves: moved formulas keep their targets, references to moved cells follow, references to overwritten cells become `#REF!`; one edit | clipboard, `xlsx_move_references` |

## Differs from what was asked or from Excel

- **There was no localized function-name table** in the repo (only German parameter labels). I added the first one, `B/✏️editor/🔤️formula-entry/localized-names.json` (394 names + 9 error names). Sources: [excel-translator.de](https://en.excel-translator.de/functions/) and [Microsoft's German function page](https://support.microsoft.com/de-de/office/excel-funktionen-alphabetisch-b3944572-255d-4efb-bb96-c6d90033e188). The Microsoft page is partly machine-translated, so only 30 names are cross-checked in the fixture. GCD=GGT is from my own knowledge (the source says GGD). ERF.PRECISE, ERFC.PRECISE and FORECAST.ETS are left in English. Error names and the `.`/`\` array column separators are not checked against any source.
- **Warning** stores the value and shows a notice that says to undo; there is no yes/no dialog. **Information** stores and shows a notice. On the reducer path without a locale the framing text is shown in both languages.
- Cut still empties the source immediately (Excel waits for the paste). Undoing a move takes two undos: paste, then cut.
- A second paste of the same cut pastes unshifted formulas again while the source stays empty.

## Not rewritten or not enforced

- Sheet remove: pivot `worksheetSource@sheet` keeps the removed name. Workbook-level custom views and VBA are untouched.
- Cut and paste: `sqref`/`ref` ranges of validations, conditional formats, merges, tables and autofilters do not move with the cells; number formats and styles do not move either.
- External links, x14 `extLst` validations and sparklines, VML anchors, chart caches.
- Table headers: structured references inside defined names; a header emptied by cut or paste keeps the old column name.
- Protection: password-protected editable ranges are treated as locked; raw XML edits (Details, Source) are not guarded.
- Validation is checked on typed entry only, not on paste (as Excel) and not on array formulas; a rule the calculator cannot evaluate accepts.
- Autocomplete, signature help and the draft preview still know English names only (input lane).

## Files shared with other stages

| Stage | Files under `B` |
| --- | --- |
| stage-full (started from its copy) | `✏️editor/📋️clipboard/🦀️.rs`, its `🧪️tests/🔬️unit/🦀️.rs`, `✏️editor/🧪️tests/🔬️unit/🦀️.rs`, `✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs` |
| fidelity (started from its copy) | `🧬️schema/🧬️mutations/🧭️canonical-edit/🦀️.rs` |
| formulas (started from live, merge needed) | `✏️editor/🎮️commands/workbook.rs` (mine: one `refuse_locked_structure` line), `🧮️recalculation/🦀️.rs` (they changed `recalculated_from`'s signature; my `xlsx_append_recalculated_caches` and `sheet_run` edits must be re-applied on theirs) |
| grid (merge needed) | clipboard `🦀️.rs`, main window `🦀️.rs`. Their `🧹️clear` calls `write` with the unchanged signature, so it gets the protection check |

Z/structure: line insert/delete does not check sheet protection from my side; it should refuse on a protected sheet.

## Checked

- `rustfmt` parses every staged `.rs` (syntax only). Types, borrows and trait bounds were checked by reading.
- Python oracles under `📕️xlsx/🔮️oracles/🔭️third-party-generators` pass: `🔀️reference-transform.py` (16 cases, openpyxl tokenizer), `🔤️formula-entry.py` (18 entries), `🛡️cell-rules.py`, `🧷️reference-places.py` (workbooks authored by openpyxl).

## Unverified

- Everything in Rust.
- That a refused entry keeps the typed text in the cell editor (no state changes on refusal; the input widget was not read).
- That the native reducer path carries `Effect::Notify`.
- That the future-function `_xlfn.` prefix, now applied to typed formulas, breaks no existing law that compares stored text.
- Exact snapshot equality after undoing a sheet removal on the openpyxl workbook.
- Native store footprint for `set-reference-places` on large charts.
- No browser run.

## Cargo targets

| Package | Target |
| --- | --- |
| `semio-s-artifact-stdio-xlsx-base-shared-formula` | `--test shared_formula_laws` |
| `semio-s-artifact-stdio-xlsx-base` | `--lib` (formula_entry, cell_rules, main window), `--test editor_laws`, `--test formula_mutation_laws`, `--test mutation_laws`, `--test array_mutation_laws`, `--test canonical_save_laws`, `--test mounted_store` |
| `semio-s-artifact-stdio-xlsx` | `--test clipboard_laws`, `--test edit_rules_laws` |
| `semio-s-artifact-stdio-xlsx-strict`, `-transitional` | `cargo check` |

No mutate-conformance scenario was written for `set-reference-places`.
