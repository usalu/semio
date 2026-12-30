# Bid comparison workbook

`bidReport(base, bids, de)` produces a formula-free XLSX snapshot with localized Summary and Positions sheets. The summary identifies the estimate, currency, bidder and dates. It shows net, VAT, gross, signed amount and percentage variance, net rank, ties, preferred bids and differing VAT rates. Ranks use rounded net cents before VAT, and percentage variance uses the absolute estimate net as its denominator. A zero estimate displays a blank percentage marker. The selected bid remains identified independently of its rank.

For comparisons with position VAT, see [the VAT workbook checks](bid-vat-report.md).

The Positions sheet groups unit and extended prices by bid. It follows the estimate hierarchy, displays its section subtotals and highlights the lowest extended bid amounts, including ties. Both sheets use frozen headings, and the details sheet also freezes identifying columns. Reports use shared monetary rounding and store all labels as literal SpreadsheetML strings. Original quantities or prices requiring more than Excel's 15 significant digits remain exact as text. Amounts outside Excel's exact cent range are rejected.

The comparison matches by unique position code and requires the same source currency, quantities and units. Bids with unresolved commercial terms, missing positions or duplicates are rejected. Workbooks contain fixed amounts, which reflect the Tender documents at export time.

Four language-neutral fixture checks and seven spreadsheet regressions passed. Strict TypeScript checking passed. Openpyxl independently opened both languages and verified amounts, ranks, price ties, warning and preferred status, frozen panes, grouped column headers and formula-safe bidder text. The independent procedure is in [verify-bid-report.py](verify-bid-report.py).
