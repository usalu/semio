# Worksheet-Scoped Formula Names After Sheet Deletion

Deleting a worksheet left pieces of its scoped names in formulas. For example, the cold rewrite consumed only `Tax` from `Old!Tax_Rate` and produced `#REF!_Rate`. It also duplicated the error when rewriting `Old!#REF!`.

The shared formula rewriter now consumes the full worksheet-scoped identifier, including underscores, periods and a leading backslash. It also consumes an existing reference error when removing its worksheet qualifier. The recalculation mutation uses the same source. The fixture checks quoted sheets, local and unqualified names in the same expression, external references, quoted literals, a normal absolute cell range, and existing reference errors.

OpenPyXL independently tokenized the seven input formulas. Replacing only the operands qualified by the removed worksheet produced all seven expected formulas, and a save and reopen retained them. The scoped Rust source limits check passed. The focused native harness compiled the exact pre-fix source and current production rewrite in one binary. The original implementation failed all seven cases. The current implementation passed all seven, and the runner exited successfully. Registered native product and browser verification remain open.

Worksheet-scoped names and their identifier characters are specified in [Microsoft's Excel names reference](https://support.microsoft.com/en-us/excel/names-in-formulas). The qualified reference and reference error productions are in the [SpreadsheetML formula grammar](https://learn.microsoft.com/en-us/openspecs/office_standards/ms-xlsx/3d025add-118d-4413-9856-ab65712ec1b0).

## Typed workbook removal

The registered test starts from the actual workbook details-pane `RemoveValue` gesture in Strict and Transitional workbooks. It verifies that the editor resolves the first mutation to the requested `RemoveSheet` and applies the complete returned batch. Its fixture starts with a sheet-local name and a global name with the same spelling. It verifies the complete formula rewrite, that the stale numeric cache is cleared or replaced by an error, and that only the global name survives. Undo must restore the exact original snapshot, and redo must reproduce the exact removal snapshot.

OpenPyXL saved and reopened the same fixture with the two distinct name scopes, removed the source sheet, saved the expected formula, and reopened the result. The surviving name and formula matched. The independent result checks package representation and name scope. OpenPyXL does not compute the product mutation or its undo.

The registered Rust mutation test has not run yet. The file-first dry run found two Cargo integration targets that share this file. Select the base crate explicitly for this law:

```text
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-stdio-xlsx-base --test formula_mutation_laws typed_removal_rewrites_qualified_local_name_and_restores_exactly
```

The targeted limits check found zero overages. The XLSX base test host is near its source ceilings, at 3,787 of 4,000 active lines, 29 of 32 files, and 233,321 of 262,144 source bytes.

## Browser package witnesses

The ticket's `xlsx-sheet-removal-browser-witness.py` prepares original and expected post-removal package controls for both profiles from the same neutral workbook fixture. Its checks resolve the worksheet relationship IDs to their physical parts and require matching content-type entries. It also checks the scoped and global definitions, formula text, and original or invalidated cache.

The four package controls passed the official ECMA schemas, covering 26 XML parts. The separate package oracle accepted the four positives and rejected six negative controls across the two profiles, covering a partial formula rewrite, a wrongly scoped surviving name, and a stale numeric cache. The generated originals are browser inputs. The expected outputs are independent controls. No browser export was produced by this check.

## Digest-pinned browser action

The replay matrix now exposes the `sheet-removal` case in both profiles. It generates an input freshly in the run's retained input directory, then validates and opens that exact file. The browser case uses the existing Details action `removeSnapshotValue` and observes the visible sheet list after removal, undo, redo, and reopening the saved workbook after an unsaved undo.

The runner sends the removal, undo and redo downloads through official schema validation and the scoped-name and formula oracle. It compares every unpacked redo part to the first removal save. Independent controls accepted an exact repack with different ZIP order and compression, and rejected a change to the workbook bytes. The browser still verifies the exact Office core it received.

All 23 input selections passed schema validation through the combined matrix. All 12 replay host tests passed, including a test that verifies the structural case dispatches its distinct package and history gates. Bun transpilation and the startup-recovery audit passed. The current-source Office publication and real workbook browser replay remain pending.
