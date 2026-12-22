# XLSX browser journeys (2026-12-22)

## Run

Serve the XLSX pane with the rebuilt Office component, then, from the repo root:

```
repo tools exec --light bun -- ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️14/GET-XLSX-PLUGIN-WORKING-END-TO-END/xlsx-user-journeys.ts"
```

- Default: both languages, all journeys, `http://127.0.0.1:6272/`.
- Options: `en`, `de`, `--url=…`, `--only=formats,bulk`, `--list`.
- Environment: `XLSX_ORACLE_PYTHON` (default `.venv` Python, openpyxl 3.1.5), `XLSX_JOURNEY_TIMEOUT_MS` (default 20 min per journey).
- Exit code 0 only if every step passed. It starts and stops only its own browsers; it starts no server.
- Output in `🗑️generated/user-journeys`: screenshots (also on failure), saved workbooks, `results.json` with verdicts and timings (no limits). The directory is replaced on each run. The window-model journey writes to `🗑️generated/journey`.
- Pure parts without a browser: `repo tools exec --light bun -- test "<ticket>/xlsx-user-journeys.test.ts"`.

The pane needs the staged features (number formats, viewer display, formula chains, bulk paste, localized clipboard). Without them `formats`, `viewer`, `localized`, `chain` and `bulk` are expected to fail.

## Coverage before

| Script | Covered |
|---|---|
| `xlsx-window-model-journey.ts` | boot layout, array tool and line, text and number entry in two grids, pin, navigator worksheet lifecycle, Source Apply/Discard, save checked by openpyxl; en and de |
| `xlsx-browser-matrix.sh` (runs `e2e-worksheet-windows.ts` of ticket 26/11/20) | Base/Strict/Transitional: single-cell copy, cut, paste; array into a pinned sheet; worksheet commands; save, reopen, viewer switch without content checks |
| `xlsx-pane-journeys.sh` | the two above plus wide shared-string workbooks (Source, one edit, save, reopen) |
| `xlsx-pane-boot.sh` | builds and serves; optional window-model journey |

Not covered: number, date and time formats; formatted values and formula results in the viewer; bulk paste, cut, clear with undo/redo; German `1,5`/`WAHR` entry, paste and copy; long formula chains; array undo and dynamic spill; undo/redo across several edits; reopen of a download in a fresh browser with content checks; large numeric workbook scrolling and typing; timings.

## Coverage after

Each journey runs in a fresh browser with its own generated workbook.

| Journey | Asserts |
|---|---|
| `formats` | 14 formats (built-in number, date, time, custom masks) on values and formula results, booleans and text results; plain draft on focus; copy unformatted; edit keeps format and recalculates; saved values, caches, format codes |
| `viewer` | same displayed texts in the viewer; no editable field |
| `localized` | typed and pasted decimals, booleans, text per language; German `1.5` stays text; copy back; saved cell types |
| `bulk` | 64 × 8 paste over 16 occupied cells; one undo/redo; 10 × 6 cut with clipboard text, undo/redo; clear one cell; paste the cut block back; whole sheet checked after saves |
| `chain` | 4096-link forward chain: head and tail after editing the seed, saved caches, undo |
| `arrays` | array tool creation, undo, redo; `=SEQUENCE(3,2)` spill, undo, redo; saved array ranges |
| `history` | three edits undone and redone one by one with intermediate states; edit after redo |
| `roundtrip` | save, reopen the download in a new browser, same display and draft, save again, openpyxl both times |
| `large` | 5000 × 8 workbook: open, 8 wheel scrolls with values, jump to last row, type, paste, saved cells |
| `window-model` | the existing eight-step journey |

Timings recorded: open, first render, viewer first render, each edit, pastes, cut, undo, redo, chain recalculation, each scroll, jump, longest frame gap in `large`.

Sizes and expected texts are in `xlsx-user-journeys.json` (language-neutral).

## Verified here

- `bun test`: 8 pass, 27 expectations. openpyxl reads the generated workbooks; format expectations agree with `Intl`/`Date` and the plugin fixtures. Against `stage-full` fixtures, 12 of 14 format cases match; `date-month-name` and `clock-half-day` have no fixture case (expected texts follow `display.rs`).
- `tsc --strict` on the runner, pure module, test and imported harness: clean (fixed two type errors in `xlsx-window-model-harness.ts`).
- `--list` works; without a served pane the runner stops with `no XLSX pane answers at …`.
- `xlsx-window-model-oracle.py` gained `cached`, `numberFormats`, `exactSheets`, and now compares text and booleans by type. The window-model journey itself was not rerun with it.

## Not checked (no served pane)

No journey has run in a browser. Selectors and labels come from source reading; these are the likeliest places for a first run to fail for a reason in the script:

- Viewer cells are text-editor surfaces; the journeys read their `textarea` value. Their CSS has `min-h-[16rem]`, so rows may be very tall; check the viewer screenshot.
- Scrolling a virtualized row into view (`reveal`) is untested.
- Headless Chromium clipboard permission and the native `paste` event.
- Array line accessible name, the search toggle that reveals it, and the tool buttons.
- Dynamic formula stored as `_xlfn.SEQUENCE(3,2)` (from the storage prefix table).
- 4096 links within app capacities: the accepted 8192-link evidence is a native calculation law only.
- Selecting 10 × 6 cells by shift-click needs all of them rendered at 1600 × 1000.

## Still not covered

Strict and Base dialects in the new journeys (the matrix script covers part), mobile and touch, keyboard-only and screen-reader use, drag selection, progress and cancellation display, reload persistence, several users, `.xlsx` files produced by Excel or LibreOffice.
