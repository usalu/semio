# Worksheet lifecycle Actions journey

`worksheet-lifecycle-journey.ts` is an additive receipt-pinned browser journey for English and German. It opens the neutral two-sheet workbook, invokes the actual Actions menu staged Add Worksheet, Rename Worksheet, Move Worksheet and Remove Worksheet commands using their current `name`, `value` and one-based `position` fields, and checks navigator order after each operation. It saves after removal, focuses the grid and invokes undo, checks the restored order, saves again, and independently checks the exported sheets and retained cell values using `xlsx-window-model-oracle.py` and openpyxl. It verifies the served receipt before execution and again after each locale, and rejects an unpinned invocation. The fixture and modeled expected workbooks are independent of editor mutation code.

Example, with a served candidate and its exact site receipt SHA-256:

```sh
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️14/GET-XLSX-PLUGIN-WORKING-END-TO-END/worksheet-lifecycle-journey.ts en de --url=http://127.0.0.1:6290/ --receipt-sha256="$RECEIPT_SHA256"
```

The fixture supports Transitional and wildcard Base (`XLSX_DIALECT=base`); it deliberately refuses Strict. `XLSX_ORACLE_PYTHON` can select an interpreter with openpyxl. Outputs and verdicts are under `🗑️generated/worksheet-lifecycle-journey`.

Light verification completed: Node syntax check; neutral sequence, scenario discovery and receipt rejection (`worksheet-lifecycle-journey-check.mjs`); source inspection of command IDs, localized labels, required arguments and destructive marker; native Bun fixture generation; openpyxl 3.1.5 independent inspection of input and modeled removed/restored workbooks (`worksheet-lifecycle-fixture-oracle.py`). The model fixtures establish the expected oracle, not the result of a running editor.

The journey has not been run against a browser or release candidate. Menu reachability, actual mutations, removal confirmation behavior, save, undo and exported workbook contents remain unverified until a receipt-pinned run. An unexpected confirmation or inability to undo is reported as a failure rather than bypassed. No managed build or release was started.
