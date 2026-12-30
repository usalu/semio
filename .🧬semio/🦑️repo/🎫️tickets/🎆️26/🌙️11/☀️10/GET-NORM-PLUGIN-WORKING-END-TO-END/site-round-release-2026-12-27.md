# 🏁️ Release round of 27 December

Site on port 8794 (`~/norms-web/.out/norms/site-final-5`), one booked browser, `site-round.mjs --fresh`, 22:05 to 23:33. The served files are the same at start and end (`site-round-hashes-2026-12-27-start.txt`, `-end.txt`: index.html, app bundle, five cores).

210 tasks, 251 rows: 169 pass, 26 not applicable, 48 unsafe rows to compare by eye (judged in `site-unsafe-page-cases-2026-12-25.md`), 8 FAIL.

| FAIL | Cause |
|---|---|
| en1996, en1997 `console (refused value)` | Driver: the expected refusal line counts as a console error |
| iso16757 `console (step downloads)` | Expected: the step leaves the document while the export runs (`instance-retired`) |
| en1997 `history`, `console (history)` | Driver: the field picker ignored its skip and doubled the category 2 to 4. Fixed; rerun passes (the console row stays for the expected refusal) |
| en1997 `overtaken`, `console (overtaken)` | Driver typed two invalid values. With 3 and 1 the rerun passes. With 6 under synthetic events the field read 6 without a mark after undo; with real keys (pointer and keyboard focus, twice each) it reads 2 with the mark |
| vdi3805 `viewer names` | Keys of the document's own source record; left as is |

Open for the next version: `site-proposal-unanswered-send-2026-12-27.md`; EN 1991 `change-floor-area` accepts a negative area (the checks refuse the entry and name the field).

## After the round (28 December)

- The six rows without a verdict: VDI 3805 product identity entered by hand, safe (✗ 5 / 6). The other five cannot be entered through any field of the site (only by importing a changed document); see the table. "Not enterable" rests on a census of every input and add action in each mode tab (`site-fields-census.mjs`).
- Driver: refusal lines a check provokes and the export left midway no longer count as console faults; the four source-record keys of VDI 3805 no longer count as raw names; the field picker honours its skip; `overtaken` types two valid categories; the EN 1991 refused-value field is `floors[id=office-l1].area`. Not rerun as a whole round.
