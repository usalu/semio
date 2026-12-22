# Odd first coupon securities

ODDFPRICE and ODDFYIELD support a short first coupon when maturity aligns with the first coupon schedule, for bases 0 through 4 and nonnegative yields. The yield calculation uses bounded bracketed pricing iterations, with coupon traversal charged to the calculation budget. Long first periods, negative yields and crossings of the 1900 phantom leap day return unsupported.

The schema fixture covers two workbook epochs, three schedules and all bases. Python formulas and SciPy independently evaluate all 60 numeric cases, including [Microsoft's ODDFYIELD example](https://support.microsoft.com/en-us/excel/functions/oddfyield-function). The native pricing module passed an isolated Rust test of that example with a mocked coupon schedule. LibreOffice conversion returned cached zeros or #VALUE for both XLSX and ODS inputs, so it was not used as an oracle. The coordinated full native evaluator test remains necessary.
