# Editable export packages

Choose **Export**, select a priced destination and check the preview. If adjustments are necessary, select them explicitly and preview again. Expand **Keep an editable copy with this export**. After checking confidentiality, confirm and download the ZIP. Changing export settings clears confirmation. The ordinary download remains a separate document.

Open the .tender.zip in Tender. The working bill contains the original quantities, prices, identifiers and client details, including fields the target cannot carry. Under **Project files**, select the export or the text report to preview or download it. Save the files locally at import if desired. The report lists the original and reopened totals and every change, including the comparison without supplemental fields when available. External ZIP readers can map files/1.bin and files/2.bin using manifest.json.

This is a full priced copy. Never issue it as an unpriced request. It is unavailable for X83, ONLV requests, requests in PDFs, omitted or removed prices, and a standalone Tendering export. The ZIP carries the current editable model, the exact checked target and a report. It excludes project history and any retained original input file. Supporting files included in a target remain in that target. The separate project backup workflow can include an original input file. Each selected file is limited to 16 MiB. Prices and quantities needing adjustment remain adjusted in the standalone standards file.

## Verification

- TypeScript, 530 automated tests and five route tests passed. The package checks use fflate for independent ZIP unpacking and repacking, and Decimal.js as the report totals reference. A quantity of 0.375 remained intact in Tendering alongside an ONLV quantity of 0.38. Exact target bytes were recovered for all eleven tested priced destinations, including multi-rate SIA, Layout, PDF, XLSX and CSV.
- Chrome verified confirmation reset and suppression when prices are omitted. The standard-only ONLV recovered through the project preview matched the separate download byte for byte.
- The system WebKit and installed Firefox probes created and reopened a GAEB package, found Export.x82 and Comparison.txt, and checked suppression after removing prices. They captured the generated download in memory. An initial WebKit probe timed out before the test harness used a window and captured the object URL directly.
- The site is staged locally. No commit, push or live DNS check was performed. For remaining verification limits see [release checks](verification.md).
