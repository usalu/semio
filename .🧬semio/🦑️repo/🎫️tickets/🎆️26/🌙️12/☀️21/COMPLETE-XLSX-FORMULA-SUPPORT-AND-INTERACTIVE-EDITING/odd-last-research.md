# Odd last coupon securities

ODDLPRICE and ODDLYIELD support Actual/360 and Actual/365 for short or long periods, and bases 0, 1, and 4 when the last period is at most one quasi-coupon. Their neutral fixtures cover both workbook epochs and include [Microsoft's 30/360 ODDLYIELD example](https://support.microsoft.com/en-us/excel/functions/oddlyield-function). LibreOffice independently agrees on all 60 numeric cases; Python formulas agrees on the original 48 and on basis 0/4 of the example. For Actual/Actual the formula-engine average-year treatment differs from LibreOffice's actual coupon-period denominator, so the latter provides the independent fixture oracle.

Longer odd periods on bases 0, 1 and 4 remain unsupported pending full quasi-coupon traversal; 1900 dates crossing the phantom leap day also remain unsupported. The native fixture suite is coordinated by the parent worker.
