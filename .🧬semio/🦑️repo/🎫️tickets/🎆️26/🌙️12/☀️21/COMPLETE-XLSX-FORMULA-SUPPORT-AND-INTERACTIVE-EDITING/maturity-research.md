# Maturity-security and accrued interest

PRICEMAT and YIELDMAT use the shared workbook calendar and maturity-specific Actual/Actual year denominator, the average length of the inclusive calendar years. ACCRINTM accepts three to five arguments; omitted par defaults to 1000 and omitted basis to zero.

The published [ACCRINTM Excel example](https://www.codecogs.com/page/298/v/299) calculates 35.448230 for 1995-05-02 to 1996-03-05, rate 0.057, par 738, basis 1. Its denominator is 365.5 (308 / 365.5 * 738 * 0.057). The language-neutral fixture covers this case in both workbook date systems. Python formulas independently matches 34 numeric maturity and accrual cases; LibreOffice independently matches 27 applicable numeric cases. LibreOffice differs for the cross-year Actual/Actual cases, so those are excluded from its comparisons. The isolated Rust module harness passed two tests; the full native evaluator suite must be rerun after these edits.

The shared US 30/360 convention is used for basis 0; end-of-February edge behavior differs between independent implementations and needs direct Excel validation. PRICEMAT and YIELDMAT currently return unsupported for issue dates after settlement because independently observed behaviors diverge. ACCRINT is not implemented because its full first-interest schedule has not been validated.
