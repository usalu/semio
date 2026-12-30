# Worksheet cell protection browser smoke

`cell-protection-journey.ts` is an additive receipt-pinned English/German smoke journey. An openpyxl-authored input has worksheet protection, locked A1 and explicitly unlocked B1. Before opening, the independent oracle reopens and checks the sheet protection, each cell's protection and original values. The journey attempts to edit A1, requires a fresh `stdio.xlsx.worksheet-cell-protected` notice with the exact current localized text, verifies the original value remains visible, edits B1, saves, and uses openpyxl to verify both values and protection in the exported workbook. A fixture failure is reported separately from a UI failure. Receipt is verified before execution and after each locale.

```sh
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️14/GET-XLSX-PLUGIN-WORKING-END-TO-END/cell-protection-journey.ts en de --url=http://127.0.0.1:6290/ --receipt-sha256="$RECEIPT_SHA256"
```

The fixture supports Transitional and wildcard Base (`XLSX_DIALECT=base`), not Strict. Set `XLSX_ORACLE_PYTHON` to an interpreter containing openpyxl. Outputs and verdicts are under `🗑️generated/cell-protection-journey`. Paste and cut are outside this smoke case.

Light verification passed: Node syntax, discovery and receipt guard; openpyxl 3.1.5 input and modeled export validation; negative cases for disabled sheet protection, modified A1, locked B1 and wrong B1 value. Exact error code and translations were checked against current editor source. The browser case has not been run, so refusal, edit, notice rendering and actual export are pending a receipt-pinned candidate run. No runtime source, managed build or release was changed.
