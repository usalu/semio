# ⌨️ Native keyboard past the loaded rows

Patch: `tree-keys-reach-unloaded-rows.patch`, 22 files, sha256 `fccc6652c8f41ce451c44d2f0ce0e2ffb7d0bf78f334324846aeb533fc0bca7a`. Second batch; nothing in live. It shares no file with any other patch in this folder, so its place in the order is free. **Rust was not compiled and no test was run** (build pause); every Rust file passes the `rustfmt` syntax check and `git apply --check` passes on live.

## Do the keys stop? Yes (read, not run)

- **Tree:** `route_tree_key` works on `tree_visible_rows`, which lists mounted rows only. In `tree_key`, ArrowDown ends at the last of them and End goes there. Page keys are not handled for trees.
- **Table:** `focused_table_row_key` takes the mounted rows as the whole table. Its page size comes from the full height of the list including the space for unloaded rows (240 000 px at 10 000 rows), so Page Down jumps to the last loaded row.
- **No new rows are requested:** the host asks for rows from the scroll position. Only wheel, scrollbar, text area and select popup change that position; moving the focus never does. The focused row can therefore also leave the view.
- **Not affected:** scene tables hold all rows and already scroll with the focus. Select popups hold all entries.

## What the patch does

| Point | Behaviour |
|---|---|
| Keys | Arrow, Page, Home and End walk over loaded and unloaded rows of sections, nested rows and tables. A page is what the list shows, less one row. |
| Request | The place of the target row scrolls into view. The host then asks for the rows as after a wheel turn; there is no second request route. |
| Focus | Moves when the row has been shown, with the same `FocusChanged` as any move. Every key move also scrolls the focused row into view. |
| Announcement | The row's place in the whole list was already projected; it follows the focus. |
| While loading | Nothing waits. Further keys count on from the target. Enter, Space, F2, Left and Right do nothing until the row is there, so they cannot act on the row that was left. |
| Ending the move | Pointer press, wheel, Tab or a focus change elsewhere. |
| Shell | Keeps sending keys to the list when the row that had focus has been unloaded. |

## Tests in the patch

- `tree-keys-unloaded-rows`: a section and a table with 150 rows, 48 loaded at first. By keyboard only: ArrowDown from first to last and back; End, Home, Page Down and Page Up through the list; keys while rows load; a wheel turn ends the move. Each step checks focus, `FocusChanged`, place in the list and that the row is in view.
- `⌨️roving`: the walk rule against the browser's 11 vectors in `window-boundaries.json`, plus page and end cases.
- The first test needs `semio-ui-wgpu-light` as a test dependency of `semio-ui-wgpu-engine-scene-laws`: one line in its `Cargo.toml` and one in `🧰️framework/Cargo.lock`. **The lock line is written by hand and must not be trusted:** see “Lock file” below.

## To know

- **Changed on purpose:** in trees that read bottom to top, Up, Down, Page, Home and End now follow what is seen, as in the browser. Before, native followed the authored order. Tables keep the authored order.
- **Limit:** Shift with a move extends the selection only while the row it started from is loaded. Otherwise the focus moves and the selection stays.
- **Not covered by a test:** the shell part. Nested and bottom-to-top lists are covered by the second patch.

## Lock file

`tree-keys-reach-unloaded-rows.patch` changes `🧰️framework/Cargo.lock` by one hand-written line. When the patch is applied, that file must be regenerated with the repo's own command, `repo stage lock <stage>`, on a stage that holds the patch; it rebuilds the lock offline and checks it against the manifests. `repo limits` then confirms that the lock resolves its `Cargo.toml`. Neither has been run.

# 🌐️ Second patch: browser, one key table for both renderers

Patch: `tree-keys-shared-table.patch`, 9 files, sha256 `d877c6965baa3f3d9d269decd3bc283adb695884862d8236adda30fdd8f84610`. **Apply directly after `tree-keys-reach-unloaded-rows.patch`** (3 files in common). No other patch in this folder touches its files. Nothing in live.

## Faults in the browser

| Fault | Now |
|---|---|
| From the last nested row, or into the unloaded end of a nested list, the arrow keys skipped to the next loaded row. | They go to the unloaded row, at every depth. |
| While a row was loading, the lookup in an outer list also took rows of nested lists, so a nested row with the same place could get the focus or the wrong part was scrolled. | Only the rows of the list itself count. |
| End scrolled to the start of the unloaded part, not to the row. If the rows loaded there did not include it, the focus stayed waiting. | The row's own place is scrolled into view, again after each load until it is there. |
| In trees that read bottom to top, the wrong edge of the unloaded part was shown. | Same rule in both directions. |

The browser now behaves as native: further keys count on while rows load, also when the row that had focus is gone. Enter, Space, F2, Left and Right wait. Pointer press, wheel, Tab or focus outside the tree ends the move. **New in the browser:** Page Up and Page Down move the focus by what the tree shows, less one row; before, they only scrolled.

## Shared table

`🌳️Tree/🧪️tests/🧫️fixtures/⌨️roving/window-boundaries.json` now holds whole lists instead of single windows: 35 cases, among them nested, closed and empty lists, pages, several keys in a row and 9 cases bottom to top. The browser test and the native test `the_shared_key_table_leads_to_the_same_rows_as_in_the_browser` read the same file. The native walk test also loads rows in a nested list and in a bottom-to-top tree.

## Checked

| Check | Result |
|---|---|
| Browser Tree tests with the patch laid over live (run `20261223T122013629Z-35634-d9onck`) | 140 of 143 pass, among them the whole table and the real `Tree` component in both directions |
| The 3 others (`🔤️text-flow`) | not run to an end: Chromium for Playwright is not installed on this machine; they test text layout |
| Type check of the walk, focus and table test files (run `20261223T122010836Z-35543-iu9drr`) | no error; `🟦️.tsx` and the component test were not type-checked |
| Native row order against the table, recomputed in Python | 35 of 35 |
| Both patches applied in order on a copy of live | apply |
| Rust compile and tests, a try on screen | **not run**; `rustfmt` syntax only |
