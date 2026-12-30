# XLSX editor and viewer profile smoke matrix

`profile-smoke-journey.ts` defines six receipt-pinned browser cases: Base, Strict and Transitional, each in English and German. Base uses the wildcard app and a Transitional package; Strict uses the previously authored genuine ISO Strict OPC package. Each case independently checks the input package, opens the explicitly selected editor, verifies visible navigator sheet order, changes B2, exports and independently checks the saved value, switches to the matching viewer, verifies order/read-only cells and the displayed edited value, and selects the second worksheet. The viewer uses row/column coordinates because its read-only cells do not promise editor selection IDs. Each case rechecks the served receipt after execution.

Example against a served candidate:

```sh
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️14/GET-XLSX-PLUGIN-WORKING-END-TO-END/profile-smoke-journey.ts base strict transitional en de --url=http://127.0.0.1:6290/ --receipt-sha256="$RECEIPT_SHA256"
```

Profiles and locales can be restricted by arguments. `XLSX_ORACLE_PYTHON` selects an interpreter with openpyxl. Outputs and verdicts are under `🗑️generated/profile-smoke-journey`.

Independent checks parse ZIP and XML directly, verify the SpreadsheetML and office-document relationship namespaces, worksheet relationship target, sheet order and B2. Transitional input/output is additionally read with openpyxl. Strict is inspected directly as Strict XML, not treated as an openpyxl-supported format; the shared download integrity verifier also checks a converted copy. Neutral source fixtures are reused from the prior worksheet windows ticket without copying them.

Light verification passed: Node syntax, matrix discovery and receipt guard; native Bun generated both existing fixtures; Python ZIP/XML inspection passed on both inputs and openpyxl 3.1.5 independently read the Transitional input. The six browser cases, actual editing, viewer role switching and exported workbooks have **not** been run against a candidate. Their execution remains pending and is not a release claim. No managed build or runtime changes were made.
