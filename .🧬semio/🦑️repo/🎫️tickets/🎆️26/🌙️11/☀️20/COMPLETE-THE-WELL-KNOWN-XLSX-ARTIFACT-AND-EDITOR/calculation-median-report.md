# Median Calculation

The scalar calculator did not implement MEDIAN, leaving its cache and dependent caches unresolved. It now selects the middle numeric value in linear expected time, ignores text, logical values and blanks in references, propagates errors, and computes even medians without overflowing an intermediate sum. Changes to cells and defined names refresh dependent caches.

The language-neutral `📊️median.json` fixture was independently recalculated with LibreOffice via `calculation-median-oracle.py`; all its vectors matched, including odd and even cases, zero, tiny numbers, errors and a dependent formula. LibreOffice differs from Excel on logical values in referenced ranges and on all-nonnumeric ranges, so these are separately covered according to [Microsoft's MEDIAN documentation](https://support.microsoft.com/en-au/excel/functions/median-function) and Excel's `#NUM!` empty-numeric behavior. The full native `calculation_laws` suite passed 30 tests.

`repo test-file` did not settle after more than 90 seconds; `repo exec` failed because the graph service required an exact managed workspace Source binding, and `repo cargo` reported an installed contract/schema mismatch while reinstall was running. The test was therefore run with a native Cargo fallback. The prior unsupported-function regression now uses STDEV.
