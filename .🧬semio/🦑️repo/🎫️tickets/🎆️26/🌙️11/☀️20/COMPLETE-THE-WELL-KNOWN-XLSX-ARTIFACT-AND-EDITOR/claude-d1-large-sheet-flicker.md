# D1: editor flickers forever for worksheets with more than about 32 used rows

Status: root cause found and fixed in the guest window ledger; native regression tests pass; browser assertion added; the fix is verified in the browser (stable, no oscillation). A separate Details-tree regression appears in the full e2e run with the rebuilt wasm (see "Open").

## Bisect
`d1-bisect-rows.sh` (3-column inline sheets, `BISECT_ROWS=... e2e-bisect-make.ts`): 35 and 38 used rows stable, 40 rows flicker. Grid extent is used rows + 50, so 88 total rows are stable, 90 flicker.

## Root cause
The probe (`e2e-probe-flicker.ts`, `PROBE_HEAD=1`) shows the grid is rendered inside the tree item and grows to its full logical height (2160 px for 90 rows). The table's own observer then asks for `n = total` rows (90), plus 8 columns, while the tree observer asks for `xlsx-sheets` and `xlsx-sheets<US>xlsx-sheet-0`.

Guest side, `TreeWindows::seated` (`🪟️window-kits/🌳️tree/🦀️.rs`) reserves `1 + rows` per host request out of the 103-record body budget in key order. The host never files a request for an ancestor it is not measuring at that instant (the root `xlsx-sheets`, which holds 0 rows in the DOM during the dance). With 90 rows the descendants reserved the whole ledger (2 + 91 + 8 = 101, plus the root container node), so the unrequested ancestor's first paint (`grant_unreserved`) got 0 rows. The worksheet item disappeared, the host dropped the grid request, the ancestor got its row back, the grid mounted and asked for 90 rows again: a permanent mount/unmount loop (about every 150 ms). At 88 or fewer total rows the reservations stayed below the budget, hence the threshold.

Native reproduction (`grid_shape_under_requests` in the xlsx base window unit tests): requests `item + grid(90) + cols(8)` without the root request gave a root with 0 children for every sheet size.

## Fix (right layer: the window ledger, no magic numbers)
`TreeWindows::seated` now holds back `IMPLIED_ANCESTOR_RECORDS` (its own node plus one row = 2) from the reservation pool for every enclosing window path of a request that the host did not file itself. A deep window that asks for the whole ledger therefore degrades to a bounded shorter run while its parents always keep a row. `reserved` is the sum of the actual reservations (the held records stay available to the first paint of the ancestors).

## Files changed
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🌳️tree/🦀️.rs`: `seated` + `IMPLIED_ANCESTOR_RECORDS` (the file also carries another agent's concurrent `tree_window_indexed_rows` change, `surface_subtree_cost` / `tail` / `seats`; not mine).
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🧪️tests/🔬️unit/🦀️.rs`: regression test `deep_window_requests_never_starve_their_unrequested_ancestors_of_rows` (rows 38/40/51/200 x five request shapes, asserts the item stays mounted and the grid keeps a non-empty bounded window), helper `grid_shape_under_requests`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️app-window-kits/🦀️.rs`: kit-level test `a_deep_window_asking_for_the_whole_ledger_leaves_its_unrequested_ancestors_a_row` (not run: its crate `semio-plugin-tests-14` currently fails to compile with 106 foreign errors, e.g. `built_carrier_text` missing in `artifact_app_laws`).
- Ticket folder: `e2e-features.ts` (checks `large-sheet:stays-mounted` and `large-sheet:bottom-row-reachable` on the 51-row strict marketplace fixture), `e2e-probe-flicker.ts` (head dump and wait env), `e2e-bisect-make.ts` (`BISECT_ROWS`), scripts `d1-bisect-rows.sh`, `d1-native-test.sh`, `d1-kit-test.sh`, `d1-e2e-all.sh`, `d1-details-probe.ts`, `d1-features-trace.ts`, `d1-boot-check*.ts`, `d1-walk.py`.

## Results
- Native: `repo cargo ... test -p semio-s-artifact-stdio-xlsx-base --lib`: 49 passed, 0 failed (includes the previously failing grid tests and the new regression test).
- Wasm: `claude-office-rebuild-publish.sh` rebuilt, published and activated `stdio-office` (build attempt 1 exit 0).
- Browser (fresh dev server on 6073, see below): the 51-row `r51c12` probe shows 0 window messages in the settled window (before: ~150 per 4 s). `e2e-features.ts en`: `open:strict` PASS, `large-sheet:stays-mounted` PASS (12 samples over 6 s, the grid element is the same node); `large-sheet:bottom-row-reachable` initially asserted A50/A51 and FAILED because scrolling to the bottom shows the last extent rows (up to A101), not A51; the assertion now requires a row of A90 or beyond after scrolling to the bottom (edited after that run, not re-run: see Open).

## Open (not resolved here)
1. The served 6072 dev server is wedged: `/@vite/client` answers `text/html`, so every module import fails and the shell never boots (`semioOsReady` is never set; no page error). A second server from `claude-fulls-serve.sh s 6073` serves it correctly, so all browser runs above used `http://127.0.0.1:6073/`. 6072 needs a restart by its owner. The 6073 server is still running.
2. With the rebuilt wasm, the Details-tree steps of `e2e-features.ts` fail (18 FAIL, all Details based: `recalc:dependents-shown-before-save`, `undo/redo` cache checks, `details:parts`, shared-string/rename/insert/remove via Details, `saved:*`). Trace (`d1-features-trace.ts`): the deep Details chain filed by the host is complete (every ancestor is filed, so the new implied-ancestor hold is inert there), but once the chain reaches the sheetData rows window (`n=20`) and the row's cells (`n=8`) the guest answers collapse back to `fields:3` and the chain oscillates. This coincides with another agent's uncommitted change in the same file (`tree_window_indexed_rows`: `surface_subtree_cost`, `missing`, `tail`, `seats`), which is in the built wasm and charges nested subtree records differently. Not attributed with a controlled build (a rebuild with that hunk removed would touch their live edit). Whoever owns that hunk should rerun `d1-features-trace.ts en http://127.0.0.1:6073/` (prints `CACHED B1`, expected `4`; currently `null`).
3. `e2e-features.ts de`, `e2e-journey.ts en|de` were not completed for the reason in 2 (runs were stopped; the Details steps hit their timeouts).
