# Mobile tables

## Root of the 90%/10% defect
`.course-table` pinned both rank and name as sticky columns with no width limit on the name, `nowrap`, inside a nested scroller.

## Column rules (fixture `🧫️fixtures/🗃️table-columns`, test `🧪️tests/🗃️table-columns`)
- Phone leaderboard: rank, name, points, badges; `table-layout: fixed`; no sideways scroll; headings sticky to the page scroller at `--course-clear-top`.
- Full leaderboard (tablet and up): rank + name at most 40cqi of the scroller; name wraps (never cut).
- Folded record tables (results, profile runs): unchanged folding; long values wrap on a phone.
- Crowd figures: always fold on a phone (`PHONE_PLOT_FOLD`); they scrolled sideways at 320 px for three columns.
- Workbook mockup on a phone: pinned row headings, 6rem per column, no height cap.

## Scroll edges
The shell's `data-course-scroll-fade` is set on the wide leaderboard, the board topics and the mockup scroller. Pinned columns stay sharp; the fade stands after them.

## Coordinator audit findings
- Double frame: pages behind the tiles (`leaderboard`, `learner`, `badges`, `quiz:*`) have no inline padding on a phone.
- Start of a quiz: `quiz-actions` sticks to the foot of the page.
- Period filter: even 2 x 2 grid; topic select fills its line.

## Measured in the browser (px, fixture rows in the running page's stylesheet, parts of the new CSS injected because the dev server was down)
| table | 320 | 375 | 430 |
| --- | --- | --- | --- |
| phone leaderboard rank/name/points/badges | 60/100/72/88 | 60/155/72/88 (computed) | 60/210/72/88 |
| wide leaderboard pinned rank+name (share) | 48+81 (40%) | 48+103 (40%) | 48+125 (40%) |
| workbook row heading / column | 40/96 | | |

Not seen in the browser: scroll-edge fades with the shell's binding, forced colours, the final CSS as served by vite, a results page and a crowd figure built by React.
