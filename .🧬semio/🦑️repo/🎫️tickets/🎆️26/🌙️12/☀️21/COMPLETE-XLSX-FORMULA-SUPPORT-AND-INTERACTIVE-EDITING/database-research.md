# Database worksheet functions

Implemented DCOUNT, DCOUNTA, DSUM, DAVERAGE, DMAX, DMIN, DPRODUCT and DGET for one-sheet database and criteria rectangles, field labels or numeric indices, criteria columns combined with AND and rows combined with OR, numeric comparison criteria, wildcards, and bare-text prefix matching. DCOUNT/DCOUNTA allow an omitted field. Expression criteria, array formula intersections and work beyond one million row-criteria cells remain unsupported.

The language-neutral fixture includes matching, missing, and multiple-record cases. A pandas-based independent oracle validates the selected records and aggregate numbers; formulas 1.3.4 does not implement these functions. A cache-invalidation regression covers criteria edits. Rustfmt parsed the module, with style differences; native testing is coordinated separately.

The [Microsoft DPRODUCT description](https://support.microsoft.com/en-us/excel/functions/dproduct-function) describes field and database arguments. The [DGET reference](https://www.xelplus.com/excel-dget-function/) describes prefix matching and the no-match and multiple-match cases. [LibreOffice Calc documentation](https://www.mclibre.org/descargar/docs/manual-lo/lo-guide-calc-24-2-en-2024-03.pdf#page=487) independently records empty-result aggregate conventions.

DVAR, DVARP, DSTDEV and DSTDEVP use an origin-centered online variance and preserve sample/population empty-set errors. The neutral fixture includes large baselines and one/no-record cases. Pandas independently confirmed the sample and population variance and deviation results, including the large-baseline case. Rustfmt parsed the module with formatting differences; native execution is still pending capacity.
