# Receipt-pinned Freeze Top Row / Unfreeze journey

`freeze-menu-journey.ts` is an additive EN/DE browser journey for the current desktop XLSX editor. It stages a 140-row workbook with `A1` and `A2` populated, chooses the actual `freeze-top-row` and `unfreeze-panes` commands from View, fills each staged `name` argument with the workbook's worksheet name, and executes the command. The source contracts checked are `✏️editor/🎮️commands/workbook.rs::with_commands`, `🛠️ShellHelpers/🎛️command-registry/🟦️.tsx` staged controls, and `🗣️Interpreter/🧱️node-tree/🟦️.tsx::TableView` row and scroll DOM.

After Freeze, the test scrolls until later logical rows are materialized and checks that row zero remains sticky inside the actual scroll viewport. After Unfreeze, it checks that the first row is no longer sticky and leaves the viewport when scrolling. Each state is downloaded and checked independently with openpyxl through `xlsx-window-model-oracle.py`: frozen must have `freeze_panes == "A2"`, unfrozen must have `None`, and the A1, A2 and final-row values must survive. With focus explicitly on the grid row, a final keyboard undo and redo must switch the row's sticky state back and forth. This is an authored assertion; no runtime behavior or history admission has been proven by the cheap checks.

List the seven assertions without a browser:

```sh
node --experimental-strip-types "$T/freeze-menu-journey.ts" --list
```

Run only after serving the exact candidate and obtaining the SHA-256 of its `.semio-site.json`:

```sh
XLSX_ORACLE_PYTHON="$PWD/.venv/bin/python" repo tools exec --light bun -- "$T/freeze-menu-journey.ts" en de --url=http://127.0.0.1:6290/ --receipt-sha256="$RECEIPT_SHA256"
```

The receipt is mandatory and checked before any browser session and again after each locale; verdicts, downloads and failure screenshots are written under `🗑️generated/freeze-menu-journey`. The generated workbook is Transitional; the default editor is Transitional and `XLSX_DIALECT=base` selects wildcard Base. Strict is refused until a matching fixture exists. This journey does not claim freeze columns, split panes, mobile/WGPU rendering or an in-flight cancellation.

Cheap verification in this pass: `node --check` accepted the journey; `freeze-menu-journey-check.mjs` validated the neutral fixture and schema, discovered seven steps, rejected an unpinned invocation, and checked command labels, staged-form IDs and table DOM contracts against live source. The cached Bun fixture builder wrote the exact input; openpyxl independently confirmed its A1/A2/final-row content and no initial freeze. The same saved-file oracle accepted separately simulated frozen and unfrozen workbooks and rejected the opposite pane expectation. **No browser journey was run**, no served candidate or receipt was supplied, and the simulated pane files are not application exports.
