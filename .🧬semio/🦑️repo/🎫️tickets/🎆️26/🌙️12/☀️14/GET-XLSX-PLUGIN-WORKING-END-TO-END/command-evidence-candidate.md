# Candidate command evidence

The 2026-12-24 audit is exploratory evidence, not a release gate: it used a fixed local server and an unrelated HTML modification time, swallowed group and session exceptions, and allowed commands without expected results. Its independent openpyxl saved-file assertions are useful when paired with explicit command outcomes.

`xlsx-command-evidence.ts` is a separate, bounded English Chromium check. It requires the exact candidate directory URL and SHA-256 of its `.semio-site.json`; checks that receipt before and after the browser session; generates a fresh openpyxl fixture; invokes Bold, Sort A to Z, Insert Chart from Selection and Add Worksheet; saves once; and checks the resulting workbook using openpyxl and ZIP parts. It requires one successful row per command and all four independent save assertions. Missing or duplicate rows, failed checks, failed selections, console/session faults, delayed redraws, missing downloads, receipt errors and exceptions fail the process. It leaves the normal 15-lane promotion matrix unchanged.

From the repository root, with the candidate server running and the digest from the candidate receipt, invoke:

```sh
repo tools exec --light bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️14/GET-XLSX-PLUGIN-WORKING-END-TO-END/xlsx-command-evidence.ts' --url=http://127.0.0.1:PORT/ --receipt-sha256=SHA256 --out='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️14/GET-XLSX-PLUGIN-WORKING-END-TO-END/🗑️generated/command-evidence-candidate'
```

The output directory must not already exist. Set `XLSX_ORACLE_PYTHON` to a Python with openpyxl if the repository virtual environment does not provide it. Results, screenshots, fresh input workbook and saved workbook are in that directory; `command-evidence.json` records the URL, receipt and final verdict.

Verification: `repo tools exec --light bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️14/GET-XLSX-PLUGIN-WORKING-END-TO-END/xlsx-command-evidence-validation.test.ts'` passed. It exercises valid evidence and eleven missing, duplicate and failed evidence fixtures; an argument-free runner invocation correctly failed. The candidate browser check has not yet been run. This check covers only the four named commands, one locale and one browser; its results do not establish full product readiness.
