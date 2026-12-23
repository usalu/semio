# Slice: array arguments (computed arrays)

Stage `/private/tmp/claude-501/s/120007659144/scratchpad/feat-array-arguments` (`tree/`, `base.txt`) over `features-large`.
`B` = XLSX base subset, `C` = `B/🧬️schema/🧮️calculation`.

## Places that read array arguments (before the change)

| Group | Places | Read through |
| --- | --- | --- |
| Folds | `fold_numbers` (SUM, PRODUCT, AVERAGE, MIN, MAX, MEDIAN, NPV), `fold_booleans` (AND, OR, XOR), `count` (COUNT, COUNTA), `texts` (CONCAT), LARGE, SMALL | own match on `Operand` |
| Text | TEXTJOIN delimiter and texts, ARRAYTOTEXT | `Operand`, `computed_array`, `worksheet_array_values` |
| Statistics | `fold_numbers` users (STDEV, VAR, PERCENTILE, QUARTILE, PERCENTRANK, TRIMMEAN, MODE, shape statistics), `fold_including_text` (AVERAGEA, MAXA, ...), RANK, MODE.MULT | `Operand` |
| Paired | CORREL, PEARSON, COVARIANCE.*, COVAR, SLOPE, INTERCEPT, RSQ, STEYX, FORECAST*, SUMX2MY2, SUMX2PY2, SUMXMY2 | `paired_series` |
| Tests | T.TEST, F.TEST, CHISQ.TEST, Z.TEST, PROB, FORECAST.ETS.STAT | `Operand`, `worksheet_array_values` |
| Lookup | INDEX, MATCH, VLOOKUP, HLOOKUP, LOOKUP, XLOOKUP, XMATCH, ROWS, COLUMNS | `Operand`, `computed_array` |
| Financial | IRR, MIRR, XIRR, XNPV (`cash_flow_values`), FVSCHEDULE, SERIESSUM, GCD, LCM, PERCENTOF, business day holidays | `Operand` |
| Other | IMSUM, IMPRODUCT, SUMPRODUCT, MMULT, MINVERSE, MDETERM, shaped functions (`ShapeContext::input`) | `Operand`, `input` |
| Reference only | ROW, COLUMN, AREAS, OFFSET, CELL, ISREF, ISFORMULA, FORMULATEXT, SHEET, SHEETS, RANK*, SUBTOTAL, AGGREGATE (reference form), COUNTBLANK, criteria ranges of *IF(S), database arguments | real areas |

## Plan

1. `C/🎛️functions/argument-kinds.json`: every function parameter is `s` (single value), `a` (array) or `r` (reference only); compiled by `build.rs`.
2. `C/🧊️arguments`: one place. A computed array is bound as a virtual area (rows, columns, held cells; the blank lines of a whole column are one repeated line), so consumers read it like a reference. `call` binds before dispatch.
3. `ShapeContext::input` becomes the one array evaluator: scalar functions, IF and friends are applied element by element; `expression` (array formulas) uses it and fits the result to the range.
4. Array semantics only in array formulas and in arguments that force arrays; plain formulas keep their evaluation.
5. The planner takes any array expression; the editor stores a formula as a dynamic array when it needs array behaviour.
6. Table-driven law over every array parameter, Python oracle, counting law for whole columns.

## State (2026-12-23, second pass)

Written in the stage; not compiled and no Rust law run. Checked: `rustfmt` parses the calculation and formula sources over
`features-large`; `🧪️tests/🔬️unit/array-arguments.py` (numpy, SciPy) builds the expectations of 177 cases and checks that the
cases name all 138 functions with an array parameter and that `argument-kinds.json` matches `signatures.json`.

Second pass: `INDEX` with row or column 0 (also of computed arrays), the range operator (`A1:INDEX(...)`, parsed as the call
`:`), `XLOOKUP` returning rows or columns, operators over unequal shapes (`#N/A` padding), delimiter lists of `TEXTBEFORE` and
`TEXTAFTER`, and no refusal at entry for a formula the parser reads: what cannot be calculated is stored as a dynamic array
marked `ca="1"` with `#NAME?` (a name that is no function), `#CALC!` (other, also a circular reference) or `#NUM!` (too large).

Still refused at entry: a cell inside another array that is not its anchor, merged cells, a pivot report, a result or edit
past the gesture limits, replacing a stored array over 1,024 cells that cannot be calculated (undo).

Not done: the crate split. The calculation library is about 11,500 lines and 600 KB against 4,000 lines and 256 KB.
Modules without `Calc` are about 1,700 lines, so moving pure functions does not reach the limit; it needs a host trait that the
function families implement against, in several crates, done on a compiling tree. The distributions package is the model.

Limits:
- A plain formula keeps its evaluation: operators over ranges inside a call stay `#VALUE!` where a spreadsheet program
  would intersect.
- `INDEX` with an omitted column on a block still takes the first column; multiple areas are not supported.

Packages to build and test: `…-xlsx-base-formula`, `…-base-calculation` (`--lib`, `--test calculation_laws`,
`--test array_calculation_laws`, `--test formula_semantics_laws`), `…-base-cell-edit`, `…-base-mutations`, `…-base`
(`--test editor_laws`).

Editor law `every_readable_formula_is_entered_as_an_array_with_its_value_or_its_error` (fixture `entered` in
`🌊️automatic-spill.json`): unknown function, circular reference, empty array, error result, styled cell, cell with a value.
The replacement case that expected a refusal for blocked growth now expects `#SPILL!` with the occupant kept and one undo,
as typing does in a spreadsheet program. Not run. Package `…-xlsx-base` (`--test` of the editor unit laws).

## Optional arguments (2026-12-23, late)

`🎛️functions/argument-defaults.json` states, per optional parameter, `=v` (omitted or empty takes `v`), `~v` (omitted takes
`v`, empty counts as zero), `-`/`0` (absence has its own meaning). The values are from Excel's documentation as remembered,
not looked up in this session. `GROUPBY`, `PIVOTBY` and `FORECAST.ETS.STAT` take their defaults; `INDEX` with an omitted
column gives the whole row in array formulas. Law `optional-arguments` calls 143 functions; Python computes 53 results, the
others are only compared between spellings. Not built or run.

## Known limits

- A plain formula from a file keeps its evaluation: operators over ranges inside a call give `#VALUE!` where a spreadsheet
  program would intersect.
- `PIVOTBY`: one value column, no shown field headers, no sort by value, `relative_to` 3 and 4 (parent totals) refused.
- `GROUPBY`: sorting by a value column only with one row field; a sort order vector is not supported.
- No `FORECAST.ETS`, `.CONFINT`, `.SEASONALITY`: Excel does not document how it fits the smoothing parameters, so our values
  would differ from its values. A typed formula is stored as `#CALC!` marked for recalculation.
- Forecast smoothing: only `FORECAST.ETS.STAT` statistic 8 (step size) on a regular timeline; no `FORECAST.ETS`.
- `INDEX` over several areas is not supported; `MUNIT` above 64 is not calculated.
- `RANDARRAY` is not in the optional-argument law (volatile).
- Refused at entry: a cell inside another array that is not its anchor, merged cells, a pivot report, a result or edit past
  the gesture limits, replacing a stored array over 1,024 cells that cannot be calculated.
- The calculation crate is far over the source limit (about 4,000 lines and 256 KB); it needs a host trait and several crates.

## Defaults checked against the reference (2026-12-23)

| Function | Source | Wording |
|---|---|---|
| DISC | https://support.microsoft.com/en-us/office/disc-function-71fce9f3-3f05-4acf-a5a3-eac6ef4daa53 | basis omitted is 0 |
| INTRATE | https://support.microsoft.com/en-us/excel/functions/intrate-function | basis omitted is 0 (0 US 30/360, 1 actual/actual, 2 actual/360, 3 actual/365, 4 European 30/360) |
| PRICEDISC | https://support.microsoft.com/en-us/excel/functions/pricedisc-function | basis omitted is 0 (0 US 30/360, 1 actual/actual, 2 actual/360, 3 actual/365, 4 European 30/360) |
| RECEIVED | https://support.microsoft.com/en-us/excel/functions/received-function | basis omitted is 0 (0 US 30/360, 1 actual/actual, 2 actual/360, 3 actual/365, 4 European 30/360) |
| YIELDDISC | https://support.microsoft.com/en-us/excel/functions/yielddisc-function | basis omitted is 0 (0 US 30/360, 1 actual/actual, 2 actual/360, 3 actual/365, 4 European 30/360) |
| COUPDAYBS | https://support.microsoft.com/en-us/excel/functions/coupdaybs-function | basis omitted is 0 (0 US 30/360, 1 actual/actual, 2 actual/360, 3 actual/365, 4 European 30/360) |
| COUPDAYS | https://support.microsoft.com/en-us/excel/functions/coupdays-function | basis omitted is 0 (0 US 30/360, 1 actual/actual, 2 actual/360, 3 actual/365, 4 European 30/360) |
| COUPDAYSNC | https://support.microsoft.com/en-us/excel/functions/coupdaysnc-function | basis omitted is 0 (0 US 30/360, 1 actual/actual, 2 actual/360, 3 actual/365, 4 European 30/360) |
| COUPNCD | https://support.microsoft.com/en-us/excel/functions/coupncd-function | basis omitted is 0 (0 US 30/360, 1 actual/actual, 2 actual/360, 3 actual/365, 4 European 30/360) |
| COUPNUM | https://support.microsoft.com/en-us/excel/functions/coupnum-function | basis omitted is 0 (0 US 30/360, 1 actual/actual, 2 actual/360, 3 actual/365, 4 European 30/360) |
| COUPPCD | https://support.microsoft.com/en-us/excel/functions/couppcd-function | basis omitted is 0 (0 US 30/360, 1 actual/actual, 2 actual/360, 3 actual/365, 4 European 30/360) |
| PRICE | https://support.microsoft.com/en-us/excel/functions/price-function | basis omitted is 0 (0 US 30/360, 1 actual/actual, 2 actual/360, 3 actual/365, 4 European 30/360) |
| DURATION | https://support.microsoft.com/en-us/excel/functions/duration-function | basis omitted is 0 (0 US 30/360, 1 actual/actual, 2 actual/360, 3 actual/365, 4 European 30/360) |
| YIELD | https://support.microsoft.com/en-us/excel/functions/yield-function | basis omitted is 0 (0 US 30/360, 1 actual/actual, 2 actual/360, 3 actual/365, 4 European 30/360) |
| PRICEMAT | https://support.microsoft.com/en-us/excel/functions/pricemat-function | basis omitted is 0 (0 US 30/360, 1 actual/actual, 2 actual/360, 3 actual/365, 4 European 30/360) |
| YIELDMAT | https://support.microsoft.com/en-us/excel/functions/yieldmat-function | basis omitted is 0 (0 US 30/360, 1 actual/actual, 2 actual/360, 3 actual/365, 4 European 30/360) |
| AMORLINC | https://support.microsoft.com/en-us/excel/functions/amorlinc-function | basis omitted is 0 (0 US 30/360, 1 actual/actual, 2 actual/360, 3 actual/365, 4 European 30/360) |
| AMORDEGRC | https://support.microsoft.com/en-us/excel/functions/amordegrc-function | basis omitted is 0 (0 US 30/360, 1 actual/actual, 2 actual/360, 3 actual/365, 4 European 30/360) |
| ODDLPRICE | https://support.microsoft.com/en-us/excel/functions/oddlprice-function | basis omitted is 0 (0 US 30/360, 1 actual/actual, 2 actual/360, 3 actual/365, 4 European 30/360) |
| ODDLYIELD | https://support.microsoft.com/en-us/excel/functions/oddlyield-function | basis omitted is 0 (0 US 30/360, 1 actual/actual, 2 actual/360, 3 actual/365, 4 European 30/360) |
| ODDFPRICE | https://support.microsoft.com/en-us/excel/functions/oddfprice-function | basis omitted is 0 (0 US 30/360, 1 actual/actual, 2 actual/360, 3 actual/365, 4 European 30/360) |
| ODDFYIELD | https://support.microsoft.com/en-us/excel/functions/oddfyield-function | basis omitted is 0 (0 US 30/360, 1 actual/actual, 2 actual/360, 3 actual/365, 4 European 30/360) |
| ACCRINT | https://support.microsoft.com/en-us/office/accrint-function-fe45d089-6722-4fb3-9379-e1f911d8dc74 | par omitted is 1000, basis 0, calc_method TRUE |
| ACCRINTM | https://support.microsoft.com/en-us/excel/functions/accrintm-function | par omitted is 1000, basis 0 |
| PV | https://support.microsoft.com/en-us/excel/functions/pv-function | fv omitted is 0, type 0 or omitted is end of period |
| MDURATION | https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html | OpenFormula only: omitted arguments are 0 (Excel page refused access) |
| PMT | https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html | OpenFormula only: omitted arguments are 0 (Excel page refused access) |
| NPER | https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html | OpenFormula only: omitted arguments are 0 (Excel page refused access) |
| IPMT | https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html | OpenFormula only: omitted arguments are 0 (Excel page refused access) |
| PPMT | https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html | OpenFormula only: omitted arguments are 0 (Excel page refused access) |
| FV | https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html | OpenFormula only: omitted arguments are 0 (Excel page refused access) |
| RATE | https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html | OpenFormula only: fv 0, type 0, guess 0.1 |
| DB | https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html | OpenFormula only: month 12 |
| DDB | https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html | OpenFormula only: factor 2 |
| VDB | https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html | OpenFormula only: factor 2, no_switch FALSE |
| IRR | https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html | OpenFormula only: guess 0.1 |
| XIRR | https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html | OpenFormula only: guess 0.1 |
| DAYS360 | https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html | OpenFormula only: method FALSE (US) |
| YEARFRAC | https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html | OpenFormula only: basis 0 |
| EUROCONVERT | https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part4-formula/OpenDocument-v1.3-os-part4-formula.html | OpenFormula only: full_precision FALSE; no rounding without triangulation_precision |
| VLOOKUP | https://support.microsoft.com/en-us/excel/vlookup-function | range_lookup omitted is TRUE (approximate) |
| HLOOKUP | https://support.microsoft.com/en-us/excel/functions/hlookup-function | range_lookup TRUE or omitted is approximate |
| MATCH | https://support.microsoft.com/en-us/excel/functions/match-function | match_type omitted is 1 |
| XLOOKUP | https://support.microsoft.com/en-us/excel/functions/xlookup-function | missing if_not_found gives #N/A; match_mode 0; search_mode 1 |
| XMATCH | https://support.microsoft.com/en-us/excel/functions/xmatch-function | match_mode 0; search_mode 1 |
| LOOKUP | https://support.microsoft.com/en-us/excel/functions/lookup-function | result_vector optional |
| INDEX | https://support.microsoft.com/en-us/excel/functions/index-function | a block with only a row number gives the whole row |
| OFFSET | https://support.microsoft.com/en-us/excel/functions/offset-function | omitted height and width take those of the reference |
| INDIRECT | https://support.microsoft.com/en-us/excel/functions/indirect-function | a1 TRUE or omitted is A1 notation |
| SORT | https://support.microsoft.com/en-us/excel/functions/sort-function | ascending by default, by_col FALSE, first row or column |
| SORTBY | https://support.microsoft.com/en-us/excel/functions/sortby-function | each order ascending by default |
| UNIQUE | https://support.microsoft.com/en-us/excel/functions/unique-function | both flags FALSE |
| SEQUENCE | https://support.microsoft.com/en-us/excel/functions/sequence-function | omitted arguments are 1 |
| RANDARRAY | https://support.microsoft.com/en-us/excel/functions/randarray-function | one cell, 0 to 1, decimals |
| TAKE | https://support.microsoft.com/en-us/excel/functions/take-function | columns optional, no literal default |
| DROP | https://support.microsoft.com/en-us/excel/functions/drop-function | columns optional, no literal default |
| TOCOL | https://support.microsoft.com/en-us/excel/functions/tocol-function | ignore 0, scan by row |
| TOROW | https://support.microsoft.com/en-us/excel/functions/torow-function | ignore 0, scan by row |
| WRAPROWS | https://support.microsoft.com/en-us/excel/functions/wraprows-function | pad_with is #N/A by default (corrected) |
| WRAPCOLS | https://support.microsoft.com/en-us/excel/functions/wrapcols-function | pad_with is #N/A by default (corrected) |
| EXPAND | https://support.microsoft.com/en-us/excel/functions/expand-function | pad_with is #N/A by default (corrected) |
| TRIMRANGE | https://support.microsoft.com/en-us/excel/functions/trimrange-function | both 3 |
| LINEST | https://support.microsoft.com/en-us/excel/functions/linest-function | const TRUE, stats FALSE, known_x 1,2,3,... |
| LOGEST | https://learn.microsoft.com/en-us/office/vba/api/excel.worksheetfunction.logest | VBA page: const TRUE, known_x 1,2,3,..., new_x as known_x |
| TREND | https://learn.microsoft.com/en-us/office/vba/api/excel.worksheetfunction.trend | VBA page: const TRUE, known_x 1,2,3,..., new_x as known_x |
| GROWTH | https://learn.microsoft.com/en-us/office/vba/api/excel.worksheetfunction.growth | VBA page: const TRUE, known_x 1,2,3,..., new_x as known_x |
| REDUCE | https://support.microsoft.com/en-us/excel/functions/reduce-function | search excerpt only: omitted initial value takes the first value |
| FORECAST.ETS.STAT | https://learn.microsoft.com/en-us/office/vba/api/excel.worksheetfunction.forecast_ets_stat | data_completion 1; aggregation 0 = AVERAGE (corrected from 1); statistic numbering inferred from list order |
| TEXTBEFORE | https://support.microsoft.com/en-us/office/textbefore-function-d099c28a-dba8-448e-ac6c-f086d0fa1b29 | instance 1, match_mode 0, match_end 0, if_not_found #N/A (corrected) |
| TEXTAFTER | https://support.microsoft.com/en-us/office/textafter-function-c8db2546-5b51-416a-9690-c7e6722e90b4 | as TEXTBEFORE (corrected) |
| TEXTSPLIT | https://support.microsoft.com/en-us/office/textsplit-function-b1ca414e-4c21-4ca0-b1b7-bdecace8a6e7 | ignore_empty FALSE, match_mode 0, pad_with #N/A (corrected) |
| SEARCH | https://support.microsoft.com/en-us/excel/functions/search-function | omitted count or start is 1 |
| LEFT | https://support.microsoft.com/en-us/excel/functions/left-function | omitted count or start is 1 |
| RIGHT | https://support.microsoft.com/en-us/excel/functions/right-function | omitted count or start is 1 |
| SUBSTITUTE | https://support.microsoft.com/en-us/excel/functions/substitute-function | without instance_num every occurrence |
| FIXED | https://support.microsoft.com/en-us/excel/functions/fixed-function | decimals 2, commas kept |
| DOLLAR | https://support.microsoft.com/en-us/excel/functions/dollar-function | decimals 2 |
| NUMBERVALUE | https://support.microsoft.com/en-us/excel/functions/numbervalue-function | separators of the locale |
| VALUETOTEXT | https://support.microsoft.com/en-us/excel/functions/valuetotext-function | format 0, concise |
| ARRAYTOTEXT | https://support.microsoft.com/en-us/excel/functions/arraytotext-function | format 0, concise |
| IF | https://support.microsoft.com/en-us/office/if-function-69aed7c9-4e8a-4755-a9bc-aa8bbff73be2 | value_if_false optional; page silent on what omission returns (snippet: FALSE, empty 0) |
| SUMIF | https://support.microsoft.com/en-us/office/sumif-function-169b8c99-c05c-4483-a712-1697a653039b | without sum_range the range is summed |
| AVERAGEIF | https://support.microsoft.com/en-us/office/averageif-function-faec8e2e-0dec-4308-af69-f5576d8ac642 | range used when omitted |
| RANK | https://support.microsoft.com/en-us/excel/functions/rank-function | order 0 or omitted ranks descending |
| RANK.EQ | https://support.microsoft.com/en-us/excel/functions/rank-eq-function | order 0 or omitted ranks descending |
| RANK.AVG | https://support.microsoft.com/en-us/excel/functions/rank-avg-function | order 0 or omitted ranks descending |
| ISO.CEILING | https://support.microsoft.com/en-us/office/iso-ceiling-function-e587bb73-6cc2-4113-b664-ff5b09859a83 | significance 1 |
| PERCENTRANK | https://learn.microsoft.com/en-us/office/vba/api/excel.worksheetfunction.percentrank | VBA page: three digits |
| PERCENTRANK.INC | https://learn.microsoft.com/en-us/office/vba/api/excel.worksheetfunction.percentrank_inc | VBA page: three digits |
| PERCENTRANK.EXC | https://support.microsoft.com/en-us/office/percentrank-exc-function-d8afee96-b7e2-4a2f-8c01-8fcdedaa6314 | three digits |
| ERF | https://support.microsoft.com/en-us/office/erf-function-c53c7e7b-5482-4b6c-883e-56df3c9af349 | without upper limit from 0 to the lower |
| BASE | https://support.microsoft.com/en-us/office/base-function-2ef61411-aee9-4f29-a811-1c42456c6342 | padding only with min_length |
| BIN2HEX | https://support.microsoft.com/en-us/office/dec2bin-function-0f63dd0e-5d1a-42d8-b511-5bf5c6d43838 | without places the fewest characters (each function's page read) |
| BIN2OCT | https://support.microsoft.com/en-us/office/dec2bin-function-0f63dd0e-5d1a-42d8-b511-5bf5c6d43838 | without places the fewest characters (each function's page read) |
| DEC2BIN | https://support.microsoft.com/en-us/office/dec2bin-function-0f63dd0e-5d1a-42d8-b511-5bf5c6d43838 | without places the fewest characters (each function's page read) |
| DEC2HEX | https://support.microsoft.com/en-us/office/dec2bin-function-0f63dd0e-5d1a-42d8-b511-5bf5c6d43838 | without places the fewest characters (each function's page read) |
| DEC2OCT | https://support.microsoft.com/en-us/office/dec2bin-function-0f63dd0e-5d1a-42d8-b511-5bf5c6d43838 | without places the fewest characters (each function's page read) |
| HEX2BIN | https://learn.microsoft.com/en-us/office/vba/api/excel.worksheetfunction.hex2bin | VBA page: fewest characters |
| HEX2OCT | https://learn.microsoft.com/en-us/office/vba/api/excel.worksheetfunction.hex2oct | VBA page: fewest characters |
| OCT2BIN | https://learn.microsoft.com/en-us/office/vba/api/excel.worksheetfunction.oct2bin | VBA page: fewest characters |
| OCT2HEX | https://learn.microsoft.com/en-us/office/vba/api/excel.worksheetfunction.oct2hex | VBA page: fewest characters |
| CEILING.PRECISE | https://learn.microsoft.com/en-us/office/vba/api/excel.worksheetfunction.ceiling_precise | VBA page: significance 1 |
| DELTA | https://learn.microsoft.com/en-us/office/vba/api/excel.worksheetfunction.delta | VBA page: second number 0 |
| GESTEP | https://learn.microsoft.com/en-us/office/vba/api/excel.worksheetfunction.gestep | VBA page: second number 0 |
| LOG | https://learn.microsoft.com/en-us/office/vba/api/excel.worksheetfunction.log | VBA page: base 10 |
| BETA.DIST | https://learn.microsoft.com/en-us/office/vba/api/excel.worksheetfunction.beta_dist | VBA page: 0 and 1 |
| BETADIST | https://learn.microsoft.com/en-us/office/vba/api/excel.worksheetfunction.betadist | VBA page: 0 and 1 |
| BETA.INV | https://learn.microsoft.com/en-us/office/vba/api/excel.worksheetfunction.beta_inv | VBA page: 0 and 1 |
| BETAINV | https://support.microsoft.com/en-us/office/betainv-function-8b914ade-b902-43c1-ac9c-c05c54f10d6c | 0 and 1 |
| PROB | https://support.microsoft.com/en-us/office/prob-function-9ac30561-c81c-4259-8253-34f0a238fc49 | without upper limit the probability of the lower |
| Z.TEST | https://support.microsoft.com/en-us/office/z-test-function-d633d5a3-2031-4614-a016-92180ad82bee | sample deviation when sigma is omitted |
| ZTEST | https://support.microsoft.com/en-us/office/z-test-function-d633d5a3-2031-4614-a016-92180ad82bee | sample deviation when sigma is omitted |
| BINOM.DIST.RANGE | https://support.microsoft.com/en-us/office/binom-dist-range-function-17331329-74c7-4053-bb4c-6653a7421595 | range only with number_s2 |

Not confirmed (no page read; value from memory, search excerpts at most): FIND, FINDB, SEARCHB, LEFTB, RIGHTB, REGEXTEST, REGEXEXTRACT, REGEXREPLACE, HYPERLINK, COMPLEX, ROMAN, ADDRESS, CELL, SHEET, SHEETS, ROW, COLUMN, WEEKDAY, WEEKNUM, NETWORKDAYS, NETWORKDAYS.INTL, WORKDAY, WORKDAY.INTL, CEILING.MATH, FLOOR.MATH, FLOOR.PRECISE, TRUNC, FILTER, SCAN, GROUPBY, PIVOTBY.

Not confirmed for every function: what an **empty** argument (`f(a,)`) is read as. No page read says it; every `~` entry rests on memory.
Also not confirmed: GROUPBY/PIVOTBY labels of totals and row order (pages refused access; the argument values are from search excerpts), FORECAST.ETS aggregation numbering 1 to 6.

## Empty arguments corrected (2026-12-23, after laws-A4)

The tested fixtures show an empty argument taking the default (`FIXED(12.5,,TRUE)` is `12.50`, `ACCRINTM(..,,3)` uses par
1000), so "empty = zero" is no rule. Kept only for the last argument of `VLOOKUP`, `HLOOKUP` and `MATCH`, where community
reports (not Microsoft text: https://techcommunity.microsoft.com/discussions/excelgeneral/vlookup/1112660/replies/1112853)
describe exact matching. Every other former `~` entry with a non-zero default is `?`: the engine keeps what it did before and
the law asserts nothing about an empty argument. By hand in Excel: the list in `browser-1223.md`.

## Stack depth (2026-12-23)

The one aborting test was `stack_depth::deeply_nested_and_very_long_formulas_calculate_on_a_small_stack` (64 nested calls on a
1 MiB thread); the other 154 of that program passed one per process (13:33 build). A level of nesting took about 17 KiB in the
test build, almost all of it the frame of the function list (11 KiB) and the fold (5 KiB). Now `SUM`, `IF` and `ABS` stand apart
from the list (about 7 KiB a level by the measured frames), at most 160 calls stand one inside another (`MAX_CALL_NESTING`,
then `#NUM!`), and `LET`/`LAMBDA` resolve operator chains in a loop. In a browser's 8 MiB: the parser takes 96 nested calls,
recursion through `LAMBDA` stops at 64 lambda levels or 160 calls (under 4 MiB at 24 KiB a level); cell chains of any length go
through the work list. Law `recursion.rs`. Not built or run. Crash reports used: `~/Library/Logs/DiagnosticReports`.

## `array-create-unavailable` (2026-12-23)

`a_large_spill_is_resized…` and `large_stored_arrays…` failed because `scan_cm` (dynamic cell metadata) gave up after 100,000
cells: no dynamic array could be typed into a workbook with more cells. The budget is gone (one linear walk of the parts).
The one message for every path is split: `array-create-gesture`, `-worksheet`, `-clear`, `-occupied`, `-write`, `-result`, and
the partial-array message for a cell inside another array (en/de). Not built.

## Large spill: work growing with rows x rows

Sample of the built array laws (19:19 build): all time of `a_large_spill…` in `cells::patched`, which asked for every changed row whether any
later row of the sheet is unnumbered (150,000 x 100,000). Fixed in features-large with three further places found by reading: removed-row
offsets in `patched`, membership of array cells in `applied_results`, covered cells in the fallback of `outdated_results`. Not compiled or run.
Open: a 100,000-row spill still takes tens of seconds in a debug build (linear work: the workbook is applied and checked several times), so
the target of 10 s debug / 500 ms release is not shown; its steps are not cancellable; the law compares 10,000 with 100,000 rows by time, not
by counted operations.

With `XML_MEMORY_FACTOR` 115 (219 in the component) a saved file holds at most about 70,000 (40,000) added numeric results; beyond that
`encode_xlsx` leaves them out by design and `large-array/workbook.xlsx` had to shrink to 30,000 rows to be opened at all.

## Cost of typing a 100,000-row SEQUENCE

Sample of the 19:19 debug build (59 s with saving): typing 69 % (calculation applies the array once 19 %, dependency slice 12 %, settling 31 %:
applies it again 17 % and names unsent members 6 %), saving 30 % (values placed cell by cell 15 %, written again without them). One mutation
per block, not per cell; a pass over 100,000 cells costs about 7 s in debug. Changed: settling no longer stores arrays whose results exceed
the gesture, nor asks every member whether it is a formula. Expected still well above 10 s; not compiled or run. Allocations, node clones and
digests were not counted, paste was not compared, typing is not stepped or cancellable.

## Results left out of an exported file

The stepped writer is already the export path. It leaves results out not for lack of memory while writing but when the file with them would not
fit this editor when opened again (`XML_MEMORY_FACTOR`, `XLSX_MEMORY_BYTES`); it then marks the file for calculation on load and reports the
number of formulas, which the shell tells in en and de (text now says they are calculated when the file is opened). Open for decision: always
writing the values would export files this editor refuses to open again.
