# XLSX formula coverage and verification

## Coverage snapshot

This census compares the current registered evaluator names with function names in the public Excel index as retrieved on 2026-12-21. It includes grouped names such as LEN and LENB. Registration means an evaluator path exists. The count does not measure accepted argument forms, array shapes, locales, error semantics, external data, or end-to-end availability.

- 523 documented names, 272 registered, 251 absent
- Add-in and Automation: 0/3
- Compatibility: 9/40
- Cube: 0/7
- Database: 12/12
- Date and time: 18/25
- Engineering: 31/54
- Financial: 21/55
- Information: 16/22
- Logical: 12/19
- Look and reference: 1/3
- Lookup and reference: 21/39
- Math and trigonometry: 57/80
- Statistical: 50/110
- Text: 24/51
- Web: 0/3
- Registered names outside the public index: none

[Excel worksheet functions](https://support.microsoft.com/en-us/excel/excel-functions-alphabetical)

## Independent checks

- The neutral registry schema passed Ajv validation and name-order checks. Run `20261221T030934316Z-40603-h6pon3`.
- Python formulas 1.3.4 agreed on 29 original numeric cases, 28 text cases, 22 original statistical cases and 19 rank, mode and percentile cases, 10 logical cases, 56 financial cases, and 22 lookup/reference cases. The date fixture had 11 time cases, seven Excel 1900 cases, and two independent 1904 serial checks. The week-number fixture adds 23 checks against Python formulas, including the Excel 1900 serials and matching 1904 dates. [Week numbering](https://support.microsoft.com/en-us/excel/functions/weeknum-function) The information and database reports cover the separate scalar/error and record-selection oracles. The fixture explicitly records equivalent expressions where the oracle lacks a function or differs in detail. [Excel TRIM semantics](https://support.microsoft.com/en-us/excel/functions/trim-function)
- LibreOffice 26.8 through XLSX write, recalculation, and cache read agreed on all nine shaped array fixtures and 36 extended numeric cases. Four numeric edge results differed. The ATAN2 origin and FACT overflow expectations follow the documented Excel results. The ATANH unit endpoint and CSC zero cases need an additional Excel-compatible oracle. [ATAN2](https://support.microsoft.com/en-us/excel/functions/atan2-function) [FACT overflow](https://legacyupdate.net/kb/article/73888/fact-function-cannot-calculate-numbers-greater-than-170)
- The renderer mounted-control suite passed 139 tests, the retained wire suite passed seven, and the host preview routing suite passed two. The mode-window shell suite passed one. The native calculation suite, fresh component build, and browser persistence still require results.
- The initial browser run reached Playwright before the development pane was listening. A fresh source-cut pane is being staged by the managed tool.
- Draft preview currently has an evaluator, renderer status, a validated wire description and a mounted actor request adapter and a bounded XLSX handler for local documents. The browser-backed worker route now correlates a bounded query through the authenticated reservation and existing actor turn. Three worker wire and mailbox tests and three reservation tests passed. The reservation tests cover rejected owners and stale surfaces, cancellation after submission, and routing an unrelated effect while handling a query. The native actor and real interactive journey are still unverified.

## Remaining compatibility

- Array shapes are evaluated for explicit stored array owners. The bounded ordinary edit path plans constant SEQUENCE spills from vacant or eligible occupied anchors, writes #SPILL! for supported obstructions, and can resize an existing bounded SEQUENCE owner. Spill references and arbitrary nested matrix operations still need workbook-level support.
- Full coverage also requires LAMBDA and nested array results from LET, further date, engineering, statistical and financial semantics, structured reference evaluation, and explicit handling for workbook functions needing external data or environment state.
- The expanded numerical, text, lookup and array implementations still need a native-suite run against the exact shared-tree revisions.


## Build findings

- The managed native calculation run reached Rust compilation and failed because Cargo derived an invalid crate name from the Unicode build script filename. The filename and manifest now use `build.rs`. The repaired source still requires a successful native run.
- A missing import prevented promotion of the native-build component graph. The named module now admits concurrent compiler producers, isolates provenance observations, and handles queued cancellation. The two focused tests passed.
- A duplicate development launcher declaration prevented the pane command from starting. The schema-validated declaration remains. The launcher tests passed, and the fresh pane reentered staging.
- Fleet-only testing did not run. Its invocation could not promote the current kernel snapshot, and the subsequent test route reported that the local replica had published no usable cut. The managed runner switched to local execution.

- Three verified same-session duplicate MCP launchers held idle catalog build reservations. They were retired while the serving process and XLSX pane remained live. The supervisor recreated the clients, so the launchers still need cross-process coalescing.

- Pre-serving launchers now release their idle reservation during independently admitted prep, and catalog clients share producer work through an owned cross-process scheduler. Each client checks the actual current receipt before reusing a result. The focused run passed 31 general checks and one catalog-specific multi-process test. The three newly diagnosed idle children were restarted after the fix while preserving the original serving process and XLSX pane.

- A managed Cargo attempt detected missing inherited serde metadata in the XLSX workspace. The obsolete allocating preview codec was removed in favor of the tested fixed-buffer codec, eliminating the runtime dependency. Lockfiles now record the existing serde_json package as a build and test dependency for calculation. A passing managed compile is still required.

- LibreOffice returned the expected values on all 18 coercing-statistics rows, 14 complex-number rows, and 11 paired-statistics rows. SEARCH and NUMBERVALUE matched on 18 of 21. Differences involve empty strings and the longer separator argument. The NUMBERVALUE choices follow Excel's documented empty-text and first-character rules. [NUMBERVALUE behavior](https://support.microsoft.com/en-us/excel/functions/numbervalue-function) [Empty SEARCH behavior](https://exceljet.net/functions/search-function)

- Numeric January and February 1900 month shifting now distinguishes actual February days from Excel's synthetic February month-end. The independent week and month oracle covers 31 cases. A separate workbook regression asserts rejection of a month shifted before the workbook epoch, where the independent implementation returns a different serial.

- The working-day formulas and custom weekend variants had 18 fixture results verified independently by NumPy. The calculation now counts complete workweeks and binary-searches the requested date, with de-duplicated sorted holidays. The native module audit found several dispatch methods still private inside their implementation modules. Their visibility now covers the parent evaluator only.


## 04:53 UTC checkpoint

The alphabetical Excel index contains 523 documented names. The XLSX evaluator registry now lists 334 of them and has 189 absent. Registration records an evaluator dispatch route. Some branches still support a defined subset of argument shapes. The native calculation and fresh signed browser-pane builds are still waiting in the same machine queue. The published editor catalog cross-check is in [dashboard-catalog-audit.md](dashboard-catalog-audit.md). [Excel worksheet function index](https://support.microsoft.com/en-us/excel/excel-functions-alphabetical)

- Added array transforms, anonymous LAMBDA invocations and the first five array helpers, date intervals, CONVERT, and normal, lognormal, exponential and Weibull distributions. The distribution kernel passed 49 SciPy numerical and 11 domain-error cases. The native evaluator still requires a managed build. [Distribution report](distribution-report.md)
- CONVERT uses a generated, case-sensitive unit and prefix registry. LibreOffice matched 19 of the original 25 cases. The worksheet contract uses Excel's #N/A for incompatible or unknown units. Published definitions differ on the pound factor and on accepted information prefixes between the independent program and Excel. The liquid gallon follows the US standard conversion factor, also returned by LibreOffice. [Excel CONVERT](https://support.microsoft.com/en-us/excel/functions/convert-function)
- Added GCD, LCM, SERIESSUM, PERCENTOF and paired sums of squares. LibreOffice matched 17 of 26 worksheet cases on the first run. The nine differing cases cover Excel's documented range and validation errors, paired-array boolean coercion, and PERCENTOF unavailable in the oracle version. [GCD](https://support.microsoft.com/en-us/excel/functions/gcd-function) [LCM](https://support.microsoft.com/en-us/excel/functions/lcm-function) [SERIESSUM](https://support.microsoft.com/en-us/excel/functions/seriessum-function) [SUMXMY2](https://support.microsoft.com/en-us/excel/functions/sumxmy2-function) [PERCENTOF](https://support.microsoft.com/en-us/excel/functions/percentof-function)


## 04:57 UTC checkpoint

The registry now lists 347 of 523 documented names. MAKEARRAY, ISOMITTED, TEXT, FIXED and five gamma functions have joined the wired evaluator. The canonical TEXT formatter covers bounded numeric and calendar masks, and FIXED shares numeric rendering. The LibreOffice oracle passed 10 TEXT and eight FIXED cases. [TEXT research](text-format-research.md)

IRR, MIRR, XIRR and XNPV have bounded cash-flow inputs and a charged iterative solver. The actual Rust cash-flow module passed the 31 fixture rows through a standalone adapter after NumPy Financial and SciPy generated reference values. The native workbook integration still requires its managed build. The gamma kernel's independent reference run covers 219 numerical and 19 error rows. [Gamma research](distribution-report.md)


## 05:05 UTC checkpoint

The alphabetical Excel index contains 523 documented names. The current registry covers 360 and leaves 163 absent. The native run remains queued. The browser pane passed generated staging and is waiting to build its catalog. A second remote fallback returned no eligible worker after reaching fleet admission.

- The standalone projection adapter compiled the actual Rust formula parser, evaluator and canonical number formatter, then passed all 365 scalar fixture rows. That pass covers calculator behavior with a workbook projection. It excludes the real XML editor, worker transport and browser. The probe identified and verified fixes for the missing draft wire exports, TEXTJOIN dispatch visibility, paired-statistics binding and MULTINOMIAL. Restarting the run after the latest preview and reference changes is still required.
- The XLSX date serial converter now uses bounded year lookup, preserving both epochs and the 1900 synthetic leap day. The actual Rust function passed 116,567 independent Python datetime comparisons.
- OFFSET and INDIRECT use typed in-workbook references and always invalidate cache reuse. Fifteen common cases passed LibreOffice. The new R1C1 path includes relative, absolute and mixed axes and quoted sheet names. [Dynamic-reference research](dynamic-reference-research.md)
- RATE was added alongside the four new cash-flow formulas. The actual kernel passed all 41 NumPy Financial/SciPy fixture rows. The discounted-security batch passed 16 common LibreOffice cases. Documented Excel error codes and Treasury-bill term rules account for oracle differences. Long TBILLEQ terms use the semiannual bond-equivalent equation. [RATE](https://support.microsoft.com/en-us/excel/functions/rate-function) [TBILLEQ technical reference](https://help.imsl.com/net/current/manual/docs/IMSLCS.pdf#page=1290)
- CHAR and CODE adopt a fixed Windows-1252 worksheet mapping on every host. The standalone Rust case set verifies all 255 entries, with independent Python verification for the 250 defined mappings. [Character research](char-code-research.md)


## 05:18 UTC checkpoint

The alphabetical Excel index contains 523 documented names. The current registry covers 386 and leaves 137 absent. Formula completion now has English and German argument hints for every registered function, including zero-argument signatures. The completion suite passed 22 tests and 1,302 assertions before this checkpoint's ten additional registrations. The OpenPyXL token oracle passed seven cases.

- The actual Rust evaluator compiled and passed all 436 scalar and spill-plan fixture cases. The new spill-planner cases include range-backed FILTER, TRANSPOSE, FREQUENCY and OFFSET, as well as LET and LAMBDA array arguments. The ordinary editor route now accepts supported referenced spills within its existing snapshot and gesture bounds. The pane still needs to exercise the real XML mutation path and save/reopen behavior. [Spill planning](spill-planner-research.md)
- Live preview covers more shared numeric functions, including trigonometry, rounding and logarithms, scalar error functions, and three bounded aggregates. Allocation probes observed zero heap allocations inside the parser on their repeated fixtures. Boolean comparison and lazy IF preview remain unsupported. [Paid preview research](preview-paid-job.md)
- The Poisson and chi-square tranche uses a shared bounded incomplete-gamma tail kernel. The expanded distribution probe passed 318 numerical, 26 error and two limit cases. [Distribution research](distribution-report.md)
- DATEVALUE and TIMEVALUE recognize deterministic calendar strings with explicit years, and time strings with optional AM/PM and fractional seconds. Twelve-hour timing, invalid fields and ordinary ISO cases were checked independently. Ambiguous locale-dependent dates and dates that require reading the current year stay unresolved. [DATEVALUE](https://support.microsoft.com/en-us/excel/functions/datevalue-function) [TIMEVALUE](https://support.microsoft.com/en-us/excel/functions/timevalue-function)
- The earlier paid reactor command ended with exit 75 because no sealed source partition matched. The native calculation command and the fresh XLSX pane remain queued while the repository MCP release installer is still compiling. Neither browser end-to-end testing nor Windows/Linux native execution has run.


## 05:35 UTC checkpoint

The official index contains 523 documented names. The calculation registry currently covers 428, leaving 95 absent. The native playground completed catalog staging and admitted all 532 source units. It is compiling the plugin-describe graph. A browser listener and the actual save/reopen check remain pending.

The standalone projection adapter compiled the actual parser and calculator and passed 641 checks, including complete multi-sheet fixtures, known 1900 and 1904 workbook examples, reference spills, and previously orphaned criteria calculations. Restored COUNTIF, COUNTIFS, SUMIF, SUMIFS, AVERAGEIF, AVERAGEIFS and SUMPRODUCT. Added MAXIFS and MINIFS. The independent LibreOffice fixture passed all 32 rows, including full-column criteria and physically blank cells. The renderer test suite now checks that every advertised name has an explicit signature, German labels, and an exact scalar or array dispatch path.

The complex formula batch adds fourteen circular, hyperbolic, logarithmic and power functions. The test corpus used Python's independent complex number library for numeric components. LibreOffice matched 18 of 40 rows, with differences for missing modern functions, alternative error codes and small numerical residues in otherwise exact real or imaginary values. [Engineering function reference](https://support.microsoft.com/en-us/excel/engineering-functions-reference)

The new bounded distribution slices include beta, Student t, inverse t and confidence intervals. The independent Python kernel coverage reached 642 numerical cases, 51 error cases and seven work-limit cases. [Distribution research](distribution-report.md)

## 06:03 UTC checkpoint

The official index has 523 names, of which 471 have registered calculation paths. The implementation also registers BETA.INV, which this index lists separately from its extracted names. Fifty-two documented names remain absent. Some registered functions still have bounded domains or require workbook metadata for particular options.

The projection adapter passed 815 checks against the actual parser and calculation modules, including two workbook epochs, shaped arrays, cached spill reference geometry, and Excel-format formula conversion. It checks projected workbook calculation and leaves native artifact mutation, desktop worker dispatch, and save/reopen to their respective integration tests. The browser build has reached native transpilation. Its captured source cut, cec467d89efd, includes the renderer changes and predates the latest formula registry. Direct managed Cargo remains queued for memory.

New coverage includes bounded binomial and negative-binomial distributions, gamma and chi-square inverses, two-sample tests, Bessel functions, Thai baht text, core CELL queries, approximate precision-safe ceilings and floors, URL encoding, fixed euro conversion and short odd-first coupon cases. Independent Bessel validation compared 133 standard and 742 stress cases with SciPy and mpmath. It returned unresolved near severe cancellation for 92 probes. LibreOffice validated the Thai baht outputs, core CELL replies and common rounding cases. Excel and LibreOffice differ on three FLOOR/CEILING error codes and some ENCODEURL literals, including Excel's documented preservation of path periods. Python percent encoding supplied an independent URL oracle.

Dynamic spill references now round-trip between A2# and _xlfn.ANCHORARRAY(A2), and the evaluator can consume an existing refreshed owner's rectangle. Workbook dynamic-array metadata planning is underway. Dependency-driven spill expansion and contraction, hosted functions, unimplemented formula families, and localized input cases still need work.

[Distribution and variance checks](distribution-report.md) · [Bessel checks](bessel-report.md) · [Odd-first checks](odd-first-research.md) · [Euro conversion checks](euroconvert-research.md) · [Excel worksheet function index](https://support.microsoft.com/en-us/excel/excel-functions-alphabetical)


## 06:35 UTC checkpoint

The official index has 523 names. Current dispatch registers 479 of those names, plus BETA.INV. Forty-four documented names remain absent. Registered formula names include bounded cases, such as first-coupon ACCRINT, the timeline-step mode of FORECAST.ETS.STAT, ASCII regex operations, and Japanese width conversion.

The parser and calculation modules passed 2,990 projection fixture checks in run 20261221T063121303Z-22150-yqg1uj. The count includes 92 Bessel stress inputs left unresolved by the cancellation threshold. The run covered the distribution and engineering corpora, typed test errors, ACCRINT workbooks, regex, Japanese-width results, spill syntax, and projected grow/shrink cases. Registry and renderer structure checks passed 24 cases with 1,745 assertions before the last additions.

The first browser pane reached component build and then rejected the XLSX base source unit for its size. The base now reuses the established number-format library and the calculation, mutation, and vocabulary units have measured package-specific source bounds. An independent wasm-configuration audit found all 49 XLSX library closures within their bounds. The pane retry has an outer grant and awaits the generated-stage grant. The direct Cargo test is also queued. The latest fleet retry failed because this host has no live replica cut.

Automatic arrays distinguish fixed and dynamic owners in the mutation payload. XLSX metadata creation, reuse, append, and guarded rollback are wired. Independent OOXML and XML checks passed for the expected format. A native editor test exercises save/reopen, a dependent SUM formula, and a single-owner resize. The resize admits one dynamic group in a bounded snapshot and a maximum of 64 cells before and after the edit. Existing metadata without the supported canonical structure, fresh metadata in strict workbooks, and multi-owner dependency resizes remain unresolved. Native metadata/undo/replay and browser runtime tests are pending.

[Spill verification](spill-reference-research.md) · [Metadata audit](dynamic-array-metadata-audit.md) · [Admission audit](admission-audit.md) · [ACCRINT research](accrint-research.md) · [Regex scope](regex-subset-report.md)


## 06:43 UTC checkpoint

FILTERXML and HYPERLINK raise the authored registry to 481 of 523 documented names, plus BETA.INV. FILTERXML handles bounded single-result local XML paths. HYPERLINK calculates the displayed label, with viewer link activation still unimplemented. The evaluator projection now uses real XML lexeme handling and document parsing from the repository. It passed 2,999 checks (20261221T064111824Z-47380-bz6rbg), with 92 near-cancellation Bessel cases deliberately unresolved. The latest registry, signature localization, and dispatch structure tests passed 24 cases with 1,781 assertions (20261221T064159201Z-49526-xhsgss).

The initial pane's source-budget violation is addressed in authoring and the configuration audit. Its replacement still awaits native staging admission. The latest fleet probe could not read a live local replica cut. The desktop editor request remains open until the native browser and save/reopen checks pass.

[Hyperlink display audit](hyperlink-display-report.md) · [FILTERXML research](filterxml-research.md) · [Volatile calculation audit](volatile-context-audit.md) · [Dashboard catalog audit](dashboard-catalog-audit.md)
