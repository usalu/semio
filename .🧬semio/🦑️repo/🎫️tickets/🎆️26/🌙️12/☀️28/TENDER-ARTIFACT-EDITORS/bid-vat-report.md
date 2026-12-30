# Mixed VAT in bid comparison workbooks

The summary reports the sole applied VAT rate for a uniform estimate or bid and labels mixed allocations in English or German. The report compares rates on matched positions, including unpriced positions, using each document's project rate where a position has no override. The note also catches rates swapped between positions with identical net amounts and identical aggregate allocations.

Workbooks with mixed VAT add an effective-rate column to each group on the position sheet and a localized breakdown sheet. The breakdown lists each estimate and bid allocation with its rate, net amount, rounded VAT and gross amount. Both sheets use the model's integer-cent results. Uniform-rate workbooks retain the two-sheet layout, and comparison ranks still use net amounts.

All nine bid-report tests passed through `repo tools exec --light node`. The neutral fixture checks position matching, an explicit zero rate, credits, rate-bucket rounding, swaps, project defaults and equal net bids. Strict TypeScript checking passed for the implementation and test. Openpyxl 3.1.5 verified both mixed-VAT languages with a Python Decimal allocation oracle, then verified the existing localized and issued workbooks.
