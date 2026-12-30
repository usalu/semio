# Workbook structure protection browser journey

`structure-protection-journey.ts` covers the real staged Actions menu Add, Rename, Move and Remove commands in English and German against an independently authored workbook with `lockStructure` enabled. The preflight creates and reopens the input with openpyxl, verifies the lock, sheet order and cell values, and reports fixture failure separately from browser operations. Each operation requires a **fresh** notice containing `stdio.xlsx.workbook-structure-protected` and the localized message, then checks the original navigator sheet order. It exports the workbook and checks the lock, original names/order and both original cell values with openpyxl. It verifies the served site receipt before execution and after each locale.

Example against a served candidate:

```sh
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️14/GET-XLSX-PLUGIN-WORKING-END-TO-END/structure-protection-journey.ts en de --url=http://127.0.0.1:6290/ --receipt-sha256="$RECEIPT_SHA256"
```

The fixture supports Transitional and wildcard Base (`XLSX_DIALECT=base`), and deliberately refuses Strict. Set `XLSX_ORACLE_PYTHON` to an interpreter containing openpyxl. Outputs and verdicts are under `🗑️generated/structure-protection-journey`.

Light verification passed: Node syntax, scenario discovery and receipt guard; independently authored lock fixture and reopened checks using openpyxl 3.1.5; negative oracle cases for missing lock, changed cell and reordered sheet. Current Rust source supplies the exact code and translations asserted. No browser journey has run yet: actual menu reachability, four fresh notices, unchanged UI and exported workbook are pending the receipt-pinned candidate. No runtime source, managed build or release was changed.
