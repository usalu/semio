# Information Functions

The scalar evaluator now supports ISBLANK, ISNUMBER, ISTEXT, ISLOGICAL, ISERROR and ISNA for single values and references. ISBLANK checks actual cell occupancy without evaluating a formula, so a formula cell is not blank even if its value is unavailable. The other functions distinguish numbers, strings, Boolean values and the seven recognized Excel errors without coercing text. Unknown or circular formulas and multi-cell references remain unresolved rather than becoming false cached values. Dependency checking includes each information function and its argument.

The language-neutral `📊️information.json` fixture exercises blank cells, formula-generated empty strings, direct constants, numeric text, logical values, error and `#N/A` references, and a formula referencing a blank cell. `information-oracle.py` independently recalculated all 18 cases successfully with LibreOffice. The Rust regression adds type/error edits, the replacement of an implicit blank, and propagation through the supported predicates.

LibreOffice reports ISNUMBER as false for a formula that directly references a blank cell while saving its result as numeric zero. Until the Excel result is independently established, numeric/text/logical predicates on this internal empty-formula result are conservatively unsupported. ISBLANK, ISERROR and ISNA remain determined by occupancy or error status. Rust source syntax parsed; native test execution is pending the shared build queue.

## Error information and array caches

The scalar evaluator now supports `NA()`, `ISERR`, and `ISNONTEXT`. `NA()` produces the standard error cache and flows through references. `ISERR` distinguishes `#N/A` from other spreadsheet errors. `ISNONTEXT` distinguishes formula-produced empty strings from vacant cells, logicals and known errors. Unsupported evaluation stays unresolved, and exact reference dependencies remain part of cache invalidation. The bounded array evaluator reports the same error and type results, broadcasting `NA()` and applying the two predicates cell by cell to admitted range shapes.

The expanded neutral fixture covers ten additional scalar outputs and three legacy array ranges of three cells each. LibreOffice recalculated the independently written OpenPyXL workbooks and reproduced every scalar and array expectation. All 40 native calculation laws passed, including the matching scalar and array regressions. [Microsoft NA semantics](https://support.microsoft.com/en-us/excel/functions/na-function) [Microsoft information predicates](https://support.microsoft.com/en-us/excel/information-functions-reference)

A probe of `IFNA` exposed a continued interoperability difference. LibreOffice did not preserve the documented blank-reference empty-string result. Excel also assigns `_xlfn.IFNA` in saved SpreadsheetML. That function needs coverage of authoring and serialization as well as native evaluation. [Microsoft IFNA semantics](https://support.microsoft.com/en-us/excel/functions/ifna-function) [MS-XLSX future functions](https://learn.microsoft.com/en-us/openspecs/office_standards/ms-xlsx/5d1b6d44-6fc1-4ecd-8fef-0b27406cc2bf)

## Streaming numeric aggregates

`SUM`, `PRODUCT`, `AVERAGE`, `MIN` and `MAX` fold over the existing sparse range iterator without allocating a numeric vector per call. The same visitor preserves scalar coercion, sparse numbers in worksheet order and the first spreadsheet error encountered. `MEDIAN` still collects values because its rank selection needs them. The 69-case neutral formula fixture includes mixed arguments, empty ranges, two-dimensional and cross-sheet ranges, ignored range text, and numeric aggregations. The latest native calculation run passed that fixture, and a fresh independent Python formulas run reproduced all 69 cases.

## Streaming worksheet entries

Range evaluation now walks the borrowed sparse worksheet map in worksheet order. It reads stored values from each iterator entry, so it avoids both range-sized temporary vectors and a second lookup for ordinary cells. Array-cache completeness is checked against the exact intersecting physical rectangle and remains a terminal unresolved marker. `COUNTBLANK` counts from the bounded address area and subtracts physically present nonempty values, without collecting a parallel list. `AND` and `OR` accumulate one result while continuing to detect errors in the same order.

The independent `📊️streaming-ranges.json` fixture exercises seven aggregates over the full 1,048,576-row extent, ignores a second-column physical cell between the endpoints, verifies an empty-string formula, and covers boolean results and error order. LibreOffice reproduced all twelve results. The native calculation suite passed 41 of 41 in 23758. These changes remove input-sized intermediate allocations; no wall-clock benchmark was run.

## Streaming dependency comparison

Cache invalidation now compares the two sorted sparse rectangles directly. It exits when their physical cell keys diverge and checks established value and formula equality when the keys match. This removes a range-sized hash table and its construction cost. The new array dependency fixture independently recalculated the original and five edit cases in LibreOffice. The native suite passed all 42 laws in 50103.
