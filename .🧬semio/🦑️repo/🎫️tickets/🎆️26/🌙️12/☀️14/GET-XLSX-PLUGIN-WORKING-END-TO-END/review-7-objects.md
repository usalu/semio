# Review 7, objects area: compile and borrow check by reading, 2026-12-22

Stage `Z/integration-7/tree`. `B` = XLSX base subset, `E` = `B/✏️editor`, `MU` = `B/🧬️schema/🧬️mutations`. Nothing compiled or run.
rustfmt parses the three edited Rust files.

Read: `E/🖼️drawings`, `E/🗂️sheets`, `E/🖨️print`, `E/📌️annotate` (with their Rust tests), `MU/🖼️drawings` (with `chart.rs`),
`MU/🖼️set-sheet-drawing`, `MU/🗂️set-document-settings`, `MU/🧩️add-sheet-parts`, `B/📌️worksheet-pin` (`🦀️.rs`, `🪟️windows.rs`,
`Cargo.toml`), the three manifests' path dependencies, includes and `#[path]` targets (all exist), descriptor JSON (present, parses).

## Fixed

| File, line | Wrong | Fix |
|---|---|---|
| `E/🖨️print/layout.rs:460` | `running(&self, plan, number) -> [(&Sections, bool); 2]`: elision ties the result to `self`, the body returns borrows of `plan`. Borrow error, production code. | `running<'a>(&self, plan: &'a SheetPlan, …) -> [(&'a Sections, bool); 2]`. |
| `E/🗂️sheets/🧪️tests/🦀️.rs:27` | `.admit().unwrap()`: `MutationAdmission` has no `unwrap`. | The `let … Admitted(outcome) … else` form of the fill tests. |
| `E/📌️annotate/🧪️tests/🦀️.rs:34` | Same. | Same. |

The other two patterns of `review-7-editing.md` (per-leaf `ColdMutationKind` called on `XlsxMutation`, reading the private `.diff`
field) do not occur in this area. The `impl ColdMutationKind` blocks of the leaves are correct.

No certain error found in `chart.rs`.

## Behaviour doubts, not changed (by reading)

| Where | Doubt |
|---|---|
| `E/🖨️print/setup.rs:182,264` | **Damages the saved file.** A paper code outside the six of `PAPERS` is read as A4, and any page setup change (orientation, scale, order) writes `paperSize` back: B5, A6 and so on silently become A4. |
| `E/🖨️print/setup.rs:279` | **Loses file content.** A changed header or footer rebuilds `headerFooter` from nothing, dropping `scaleWithDoc` and `alignWithMargins` (undo restores them; a save without undo does not). |
| `MU/🖼️set-sheet-drawing`, `MU/🧩️add-sheet-parts` `restored` | **Undo can be refused in multi-user use.** It must reproduce the current workbook exactly, but new parts are appended at the end and a new object takes `max id + 1`. After another user inserts a part or an object, the redo differs and undo answers "changed since this edit". No data is damaged. Needs a two-user law. |
| `MU/🖼️drawings/🦀️.rs` `referenced` | Only `r:embed`, `r:id`, `r:link` count. A drawing using another prefix for the relationship namespace keeps an orphaned part and relationship after a delete. |
| `MU/🖼️drawings/chart.rs` `rewrite` | A change of type, grouping or data replaces the whole plot area: secondary axis, data labels, trend lines and manual layout go (documented in `slice-drawings.md`; wider than "per-series settings"). |
| `MU/🖼️drawings/🦀️.rs` `Change::diff` | Exact undo after deleting a middle object rests on the positional child diff; its law is unrun. |

## Not decided by reading

- Bounds behind derives and macros (`RetireOwned`, `CanonicalJsonTree`, `MutationLeaf`, the list-delta macro's `Default` and `PartialEq`,
  `retained_command_factory_admission!`), and that `dsl::MutationLeaf` accepts the three payload schemas.
- `ArtifactCommandWork: Send` for `SheetWork`: `Highlights` and `Document` look `Send`; `PdfWriter`'s decryptor was not followed.
- That the carved PDF inferences crate compiles `modules::encryption` with `sha512` public (the source function is public).
- Framework UI builder and retained-job signatures that repeat their sibling panels and jobs were compared, not all opened.
- Unchanged tests of `worksheet-pin` and its untouched modules were not opened.
- Unused-import warnings under the workspace lints.

## Behaviour defects fixed afterwards (coordinator request)

Rust laws are written, **not compiled or run**; that they fail on the old code is argued from reading only. The preservation fixture
passes its Python check (`E/🖨️print/🧪️tests/🐍️preserve.py`, run). rustfmt parses the changed Rust files.

### 1. Paper size

`PageSetup.paper` is the file's code, unfiltered; `custom_paper` holds `paperWidth`/`paperHeight`. `PAPERS` has all 41 named codes
with en/de names; 24-26 have no dimensions here. Preview and PDF: table size, else the file's size, else A4. The dialog selects the
code, or "As in the file" for a code outside the table, and a `paperNote` field names the code, its size, or says that only preview
and PDF use A4. Dimensions come from the XlsxWriter paper table (web), not from the ECMA text; none was in the repository.
Law and fixture: `🧫️fixtures/🧾️papers.json`.

### 2. A change edits only what it owns

| Writer | Was | Now |
|---|---|---|
| `pageMargins` | rebuilt | only changed sides |
| `pageSetup` | all attributes restated | only changed ones |
| `printOptions` | all four switches restated | only changed ones |
| `headerFooter` | rebuilt | changed sections and switches only |
| `rowBreaks`, `colBreaks` | rebuilt | kept breaks untouched, counts restated |
| `pageSetUpPr` | replaced | only `fitToPage` |
| `tabColor` | replaced | only the colour attributes; replaced in place |
| `sheetProtection`, `workbookProtection` | replaced; removed on unprotect | only protection and verifier attributes; removed only if empty |
| `definedNames` | every entry restated, other children dropped | only changed attributes of changed entries |

Sheet hide/unhide and `bookViews` already edited single attributes. Law and fixture: `a_change_keeps_everything_it_does_not_own`,
`🧫️fixtures/🧾️preserve.json`.

### 3. Multi-user undo

- Insert picture or chart: the inverse carries the identities added (object id, drawing, part, what was declared); undo removes those.
- `add-sheet-parts`: removes the added parts by path; refused if a part, its relationships, the copied sheet (formula results
  ignored) changed, or a formula, name or link outside points at the copy or its tables. Duplicate now always emits it, as the guard.
- Added defined names (`set-document-settings`): removed by name, sheet id and content.
- Refusals are one "English / Deutsch" message.
- Laws: `an_insertion_is_undone_although_another_user_inserted_meanwhile`,
  `a_duplicate_is_undone_by_identity_or_refused_once_others_built_on_it`, fixtures `🤝️two-users.json` (no separate Python check).

### Doubts

- **Atomic undo.** A refused duplicate undo is refused at its second step; names (and recalculation) are withdrawn first. Whether the
  store applies an undo group all or nothing was not checked. If it does not, the refusal leaves the copy without its local names.
- `add-sheet-parts` with no parts has an empty diff. Whether the store records and later inverts such a mutation was not checked.
- The refusal is not localized by the session language and uses the code `mutation.target-mismatch`.
- A page setup change still adds `pageMargins` when the sheet has none.
- Undo of an insert removes the object even if another user moved or renamed it meanwhile.
- Undo of move, describe, delete, chart change and settings replacement still requires an unchanged result.
- ECMA may give `paperWidth`/`paperHeight` precedence over `paperSize`; the order asked for is code first.
