# XLSX 3-D formula calculation witness

The production calculation parser has two separate failure paths for 3-D formulas. An unquoted qualifier such as `P1:P3!A1` enters the cell-range branch at `P1:`, consumes `P3` as a cell address, and leaves the exclamation mark unconsumed. A quoted qualifier such as `'West End:East End'!A1` enters the ordinary sheet branch with a single sheet name that contains a colon. The evaluator's area operand and cache dependency traversal each address one sheet index. Preserving formulas through worksheet deletion therefore does not establish that the revised formulas can be calculated locally.

The [independent oracle script](check-xlsx-three-d-calculation.py) writes a real Excel workbook with OpenPyXL, opens and recalculates it under LibreOffice, and compares the numeric caches recovered from the exported XLSX. The cases distinguish workbook order from sheet-name sorting and cover an excluded sheet, rectangle bounds, text and Boolean handling in a reference, quoted names, reversed endpoints, and whole rows and columns. The proposed expectations are encoded in the script. The managed oracle is queued for host admission and has yet to confirm those expectations.

Implementation should carry both local sheet endpoints and a bounded cell area from the formula vocabulary through the calculator. Resolve worksheet order in the projected workbook, traverse populated cells in the requested rectangle, and use the same area resolution in dependency checks. Keep external workbook qualifiers unresolved in the local calculator. Add the independently confirmed cases to the calculation fixture and test cache updates after an interior-sheet input edit and after a worksheet reorder. The eventual browser gate must open, edit, save and reopen the same kind of workbook.

## Implementation and verification

The parsed 3-D operand now retains both sheet endpoints. The calculator resolves the interval against workbook order and scans populated cells within its coordinates. This handles bounded rectangles and whole rows and columns without enumerating empty cells. Cache dependency traversal uses the same interval. The native neutral fixture also covers updating an input on an interior sheet and changing membership through worksheet reorder. External workbook sheet spans remain outside local resolution.

All 12 neutral numeric expectations passed independent OpenPyXL tokenization and Python aggregation. The [range oracle](check-xlsx-three-d-range-oracle.py) and [LibreOffice workbook oracle](check-xlsx-three-d-calculation.py) consume the same repository fixture. The workbook oracle is still waiting for a host memory grant, so exported workbook caches have no third-party verdict yet.

The vocabulary exceeded its 4,000 active-line ceiling on the initial implementation. The parser now shares its string and quoted-sheet scanner, and its two formula-content cursor laws run in the existing vocabulary integration target. The scoped limits check then found zero overages and reported 3,993 active lines for vocabulary. Rust compiler syntax parsing passed the new formula, calculation and test sources. The managed `calculation_laws` target remains in the scheduler. Its source seal must be reconciled with the latest edits before it can establish a current-source result.

## Browser acceptance and current-source admission

The `sheet-span` replay case is now in the managed Office matrix. It opens a four-sheet workbook, enters the neutral vector's formula in the Summary worksheet, saves, makes a sentinel edit, and reopens the saved workbook. The package oracle checks the formula text, cached numeric result, and all three untouched input cells. Both Strict and Transitional inputs passed their ECMA schema checks. Separate package controls accepted a cache of 10 and rejected a stale cache of 11 in each profile. The full input matrix passed 13 Strict and 12 Transitional selections. The Playwright TypeScript also transpiled. The current-source component still has to exercise the actual browser and save path.

The original native calculation run claimed seal `92dd10102734`. Its receipt identified the root lane, and a direct comparison found the sealed calculator, formula parser and tests predated the change. The new neutral fixture was missing entirely. That queued run was cancelled before it compiled. Its replacement requests a fresh consistent source snapshot through a named lane. Replacement seal `e3b54cde7c2a` matches the live calculator, formula parser, formula-content implementation, calculation laws and neutral fixture byte for byte. Its runtime result is still pending.

## LibreOffice result

The workbook oracle completed and matched six of twelve cached values, including the browser replay's numeric SUM, the quoted endpoints and the reversed literal endpoints. LibreOffice included the Boolean cell as 1 in the bounded SUM, COUNT, AVERAGE and MIN cases. The Excel behavior documented for [COUNT](https://support.microsoft.com/en-us/excel/functions/count-function?nochrome=true), [AVERAGE](https://support.microsoft.com/en-us/excel/functions/average-function) and [MIN](https://support.microsoft.com/en-us/excel/functions/min-function?ad=us&rs=en-us&ui=en-us) excludes logical values supplied through references. The neutral range oracle also independently verified the fixture under that behavior.

LibreOffice exported the whole-column and whole-row cases as mixed-quoted endpoint expressions and cached 18 for both, compared with 10 and 41 in the neutral fixture. Microsoft's [XLSX formula grammar](https://learn.microsoft.com/en-us/openspecs/office_standards/ms-xlsx/3d025add-118d-4413-9856-ab65712ec1b0) allows whole columns and rows after the 3-D qualifier, and describes quoting the entire range of sheet names. Preserve the existing Excel-profile expectations. The script deliberately fails on a disagreement, so the independent workbook comparison remains a partial result. Excel runtime confirmation is still missing for the disputed cases.

Microsoft also documents that moving an endpoint past the other endpoint rewrites the referenced interval. The current mutation planner recalculates after worksheet reorder but applies no formula rewrite on move. The existing native test moves an interior sheet out of the range. Endpoint moves therefore need their own mutation and exact-undo coverage. [Microsoft 3-D reference rules](https://support.microsoft.com/en-us/excel/create-a-reference-to-the-same-cell-range-on-multiple-worksheets)

## Accented worksheet qualifiers

The calculator previously resolved sheet names with ASCII-only case comparison, while the formula rewriter lowercased worksheet names before matching. The calculator now keeps the ASCII fast path and also checks lowercase Unicode spellings. Both direct worksheet references and 3-D endpoints use this resolver. [Microsoft worksheet naming requirements](https://learn.microsoft.com/en-us/openspecs/office_standards/ms-oi29500/ebf12ea5-2bb4-4af5-ab26-563f22d3f895)

The neutral formula fixture now includes the stored name `Änderung` and references using uppercase accented qualifiers. The expected caches are 10 for the three-sheet range and 3 for the direct sheet reference. The independent OpenPyXL witness saved and reopened the workbook with the original accents and formula spelling intact, then checked both calculations using range tokens. All 14 expected results passed. The calculator passed Rust syntax parsing.

The focused native regression run compares the prior staged calculator with the live calculator and awaits host admission. The earlier full native mutation and calculation run remains live on seal `1d1ec5133f79`. Its verdict can cover the earlier worksheet-move vectors, and the two new Unicode vectors need their own current-source result.

## Accented worksheet browser replay

The managed matrix now includes `sheet-span-unicode` for Strict and Transitional XLSX. The browser will enter the uppercase qualifier, save, change the open workbook, then reopen the saved file. The output oracle requires the original accented tab spellings, the entered uppercase formula and a numeric cache of 10. A populated worksheet outside the interval contributes 19 if wrongly included, so the oracle distinguishes a membership error from a successful save.

All 29 selected inputs passed their profile schema checks (15 Strict and 14 Transitional). In both profiles, package controls accepted the expected cache of 10 and rejected 29. These were authored package controls. The Office driver is still preparing the current-source publication, and the browser has yet to exercise this case.

## Unqualified whole-row and whole-column formulas

The formula parser now uses the same range-boundary parser for unqualified, sheet-qualified and 3-D references. A numeric token followed by a range separator is parsed as a worksheet row bound. Standalone numeric constants still use the existing numeric path.

The neutral fixture adds `SUM(A:A)`, `SUM(1:1)`, `SUM($A:$B)` and `SUM($1:$2)` with cells outside the current worksheet as controls. The independent OpenPyXL save-and-reopen check preserved all four formulas and verified their expected results of 9, 5, 23 and 23. All 18 fixture expectations passed the independent checker. Rust syntax passed. The vocabulary source limit is 3,990 of 4,000 active lines, with zero overages.

The focused native harness is still queued and will compile these cases from the live parser. The earlier complete Cargo suite remains active on its sealed source and predates these four cases.

## Focused harness correction

The first managed comparison compiled its baseline executable, which reproduced the whole-column regression by omitting the cache for `Summary!Z9`. Its stdout passed the previous 12 sheet-span calculations and both accented-name vectors. The driver had required a specific Unicode refusal before running the live executable, so it stopped before checking the live fixes. This attempt gives no independent native verdict on the current code.

The driver now compiles and runs the live sources first. The baseline then reports which of the documented regressions it encountered. The managed retry is active. The workbook-oracle results above still cover all 18 expectations.

## Current native formula result

The corrected focused harness exited successfully. It compiled the live Rust formula vocabulary, calculator, array evaluator and reference rewriter. All 18 calculation vectors passed, including the two accented-name cases and the four local whole-range cases. All eight worksheet-move formula and cache vectors also passed. The baseline separately failed to compute the whole-column formula. This focused test drives the production evaluation and reference code with projected fixture data. It does not exercise registered worksheet mutation history or the current browser component.

## Whole-range browser replay

The Strict and Transitional browser matrix now includes separate whole-column and whole-row journeys. Each starts with the neutral numeric inputs and a visible target outside the selected range. It enters `SUM(A:A)` or `SUM(1:1)`, saves, changes the live workbook, and reopens the saved file. The package oracle checks the original inputs, worksheet order, exact expression and numeric cache.

The expanded input matrix passed 33 schema checks (17 Strict and 16 Transitional). For each of the four profile/formula pairs, package controls accepted the expected numeric cache and rejected a cache contaminated by the other worksheet. Those were authored package controls. The current-source Office browser replay remains pending.
