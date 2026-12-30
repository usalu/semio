# Checks register navigation

The active Checks panel grouped findings by entity ID but selected the first matching ID across all registers without considering the saved diagnostic register. If a stale finding’s ID is reused in another register, or two registers contain the same ID, the action could open the wrong register. Entry lookup now uses the saved register when present and refuses navigation when findings grouped under one ID disagree about their register. An unhinted finding navigates only when exactly one current row has its ID; an ambiguous unhinted ID is unavailable. The unavailable label is now accurate for both missing and conflicting entries in English and German.

The neutral `register-collision.json` fixture covers matching element/trace, wrong register and conflicting hints. Its independent Ajv/SQLite oracle and the existing Checks and trace navigation oracles passed four tests and 17 assertions (receipt `20261228T143227249Z-80614-8hsnvq`). An authored Rust panel test checks the actual lookup and bilingual unavailable state; it has not been compiled or run. No heavyweight compiler or sealed release source was touched.

The existing ACD1 ordinal window planner remains detached from the editor, and the typed root visit plus committed-head/page holder handoff is not yet mounted. This navigation fix does not claim general durable Checks storage.

The later neutral fixture adds an unhinted collision and an unhinted unique trace. The lookup scans the full register set only when unhinted findings require uniqueness; fully hinted findings keep the early exit. Independent SQLite/Ajv and existing trace fixtures passed 2 tests and 14 assertions (`20261228T145808212Z-50091-0i9a3e`). The corresponding actual Rust panel law remains unrun.

Graph selection is filtered by current node IDs, but those IDs alone cannot prove document identity. Document replacement resets the transient window registry and increments an incarnation; the inspected interaction store and leftover overlay are separate. Existing document-change pruning retains any still-valid ID. A separate reset in the complete load path was not ruled out, so a same-ID cross-document carry is a risk rather than an observed browser failure. No document-switch source change was made on that incomplete evidence.

## Duplicate IDs within one register

A diagnostic carrying a register hint could still navigate when two current rows in that same register shared its ID: the lookup returned on the first row and checked duplicates only for unhinted findings. The validator explicitly reports duplicate IDs, so invalid or stale documents can reach this case. `entry_places` now scans the registered rows and marks a second matching row ambiguous even with a hint. Unique hinted and unhinted cases retain their existing behavior; the added full scan has a cost proportional to registered rows.

The neutral `register-collision.json` fixture now contains two trace rows sharing one ID and an expected unavailable hinted finding. The existing actual Rust panel law constructs both rows and checks the bilingual unavailable presentation, but was not compiled or run. A separate SQLite oracle and source-contract check failed against the earlier owner (`20261228T154112236Z-88955-3z5pif`) and passed after the change (`20261228T154127656Z-89958-h00i2t`, 2 tests, 11 assertions). These lightweight checks do not execute the Rust lookup or show a browser failure. No sealed release or native build was changed.

### Hinted scope and full oracle

The existing in-product SQLite oracle still selected the first hinted row, so the added duplicate case initially failed the full Architect suite. The oracle now uses an exact count per ID and optional register filter. The full suite passed 99 tests and 2,011 assertions (`20261228T154323878Z-95900-sfi7ff`).

The mounted lookup now resolves the hints once per finding group and scans only the referenced registers when every surviving group has a hint. It scans all registers if any group is unhinted, and it still reads to the end of each selected register to refuse within-register duplicates. The updated independent fixture and source-wiring checks passed two tests and 11 assertions (`20261228T154653458Z-5299-v5p3ju`). The managed compiler queued the isolated Rust check behind the descriptor build, so that isolated run was canceled before compilation. The mounted Rust test remains pending.

The entire Checks Rust owner passed the independent Rust tree-sitter parse with no errors or missing nodes (`20261228T154734237Z-6745-jisrkv`). This confirms syntax only.

A separately admitted 192 MB harness successfully type-checked and linked the exact extracted lookup with matching register-accessor signatures before the tool registry refused to execute an unregistered generated binary (`20261228T155520431Z-31583-u2ff4b`). The replacement managed run remained queued under memory pressure and was canceled by its exact PID (`20261228T160456405Z-75626-8um6g8`). The isolated seven-case run and mounted Rust test remain unexecuted.

The low-memory managed harness later compiled and executed the exact current `entry_places` function against all seven neutral cases and four scan-scope assertions (`20261228T164003797Z-74172-fzhkna`, exit 0). Its register accessors use synthetic rows with the same signatures. The independent SQLite and full neutral suite cover the same fixture. The mounted Architect native panel test still needs the actual package harness.
