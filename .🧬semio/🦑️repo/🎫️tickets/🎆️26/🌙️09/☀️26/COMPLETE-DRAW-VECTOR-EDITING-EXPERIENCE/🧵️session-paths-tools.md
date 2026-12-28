# 🧵️ Session report: paths, Booleans and tools

State: phase A finished, 2026-12-23. Phase B waits for the main session's word that the tree compiles. Paths `S`, `E`, `G` as in `🧵️paths-tools-design.md`.

## ❌ Failures and gaps first

- **No feature is usable yet.** The modules are not mounted, and no existing file has been changed. That is phase B, after the main session reports that the tree compiles.
- **No Rust of this session has been compiled.** This covers the modules and all Rust in the edit plans.
- **No TypeScript test has gone through `repo test-file`.** One run was started and stopped before any test ran, because the draw check needs the memory. The results below are hand checks: each test file run directly under Node with a small stand-in for `bun:test`.
- **Not decided or not solved:**
  - Running jobs show nothing on the canvas until they end. Cause: draw never declares a progress scope, so the framework's progress channel repaints nothing (`⏳️operation-progress/🦀️.rs:56-58` with the default `None`). The general solution for all draw jobs is `🧵️plan-job-progress.md`; raster trace, large-scene preparation and the native app are designed there, but rest on assumptions that need a running app or further reading.
  - Two fingers on the selection in the native (wgpu) canvas need the Rust camera module of the colour session to be mounted first.
  - The existing delete leaves a live Boolean layer pointing at a missing operand. The new operations refuse such shapes; the delete itself is unchanged.
  - Neighbouring pieces of divided curved shapes are fitted separately, so hairline gaps up to the fitting tolerance (0.05 units) are possible. Not measured.
- **Blocked by schema batches:** painting of variable-width strokes, the width tool and its inspector rows need batch 4 (colour session). Live corners need batch 5 (this session, after batch 4).

## ⏸️ Where to continue (session paused, 2026-12-23)

1. **Start of phase B** (only on the main session's message, after the browser proof): run `python3 -I -B check-all-plans.py`; it must show no misses. Then apply in this order, small exact edits, each file re-read right before: `🧵️plan-regions.md` A to D2, `🧵️plan-tools.md` "Phase B", `🧵️plan-outlines.md` "Phase B". Inserted lines take the line ends of their file. Claim shared files with the `repo` claim tools first.
2. **Shared framework batch, first in it:** `🧵️plan-job-progress.md` part 1, then part 3 (switching documents). Part 2 (native app) later.
3. **Later:** width tool after schema batch 4, `🧵️plan-corners.md` and live corners after batch 5, edits by others (section D3) with contract version 3 in step C, adapted to it.
4. **Waiting for a decision of the main session:** pass "this drawing is shared" to running commands. Until then `shared_drawing` in the region job answers no, and the size limits refuse nothing before the work starts (`🧮️edit-limits`; about 570 small, 195 typical or 15 very large new layers, or 1,700 deletions per edit; about 1,575 layers for a transform, 710 to 1,380 when strokes and effects keep their size; all estimated). What is left is listed under "Open: size limits" at the end of `🧵️plan-tools.md`.
5. **To prove in a running app:** a repeated edit reaches the store when the old document is no longer shown; a cancelled job's completion carries a fault; an operation finishes in the old document while a new one of the same plugin is open; duration of the save for a large drawing; paint order of controls above the native canvas.
6. **Tests to write after mounting:** the shared `consumers` row of the width profile in every consumer, whole-tree inspector fixtures, app-level laws for the tools, the "rows to add" of section D3.
7. The hand-check stand-in and the random comparison are kept in the shared notes folder, `paths-tools-handcheck/` (`all.sh`, `one.mjs`, `fuzz2.mjs`).

## 📋️ Features

"Written" means unmounted Rust and TypeScript with a shared fixture and tests. "Plan" is the edit plan that makes the feature reachable.

| Audit row | Feature | Module in `G` | Hand check (TypeScript) | Plan | Compiled | Tested | Reachable |
|---|---|---|---|---|---|---|---|
| 19 | Select same fill, stroke, width, type, appearance | `🎯️similarity` | 2 pass | regions | no | no | no |
| 45 | Align and average anchors | `⚓️anchor-alignment` | 2 pass | tools | no | no | no |
| 51 | Divide, trim, merge, crop | `✂️divide` | 4 pass | regions | no | no | no |
| 14 | Shape builder | `🧩️face-picking` | 4 pass | regions | no | no | no |
| 14 | Measure overlay (Alt) | `📏️measure`, `🏷️measure-labels` | 2 and 3 pass | tools | no | no | no |
| 12 | Knife across shapes | `🔪️knife` | 36 pass | regions | no | no | no |
| 44 | Rounded corners on path vertices | `🔘️corner-rounding` | 8 pass | corners, outlines | no | no | no |
| 41 | One-sided offset of open paths | `↔️parallel` | 4 pass | outlines | no | no | no |
| 41 | Offset of self-intersecting closed paths | exists (`🪡️region-operations/↔️offset`, main session) | not checked here | none | no | no | no |
| 34 | Repeat last transform in place | none needed | none | tools | no | no | no |
| 33 | Scale strokes and effects (on by default, as today) | `⚖️appearance-scale` | 3 pass | tools | no | no | no |
| 14 | Gradient tool | `🌈️gradient-drag` | 2 pass | tools | no | no | no |
| 14 | Curvature tool | `🌀️curvature`, `✏️draft` | 6 and 1 pass | tools | no | no | no |
| 14 | Blob brush | `🫧️blob-merge` | 3 pass | regions | no | no | no |
| 59, 14 | Variable-width stroke and width tool | `🪄️width-profile` | 11 pass | width-profile, outlines | no | no | no |
| 195 | Two-finger move, scale and turn | `🤲️similarity-parts`, framework `👆️gesture/🤏️motion` | 1 and 5 pass | tools | no | no | no |

EN and DE labels are in the plans, not yet in the terminology file.

## 🎲️ Random comparisons (hand checks, TypeScript)

- **Knife against polygon-clipping:** the first 20,000 cuts showed two defects: contours that overlap slightly were cut wrongly (70 of 551 such cases), and a trail loop inside a shape was ignored (1 case). Both are fixed in both languages, with fixture rows. Afterwards 40,000 new cuts (two seeds) gave one difference, a dropped sliver of about 0.00001 square units, and 20,000 more after the audit fixes gave two harmless rounding differences. The agent's own runs gave 0 wrong in 40,000 straight and 1,500 curved cuts; the slowest curved one took 194 ms in one go, and the job splits it into turns.
- **One-sided offset, 3,000 zigzags per seed:** with round joins no point closer than the distance, no valid part missing; one empty result with a third seed was a sliver 0.185 units long, dropped on purpose at a tolerance of 0.05. Miter and bevel were only checked for finite output and the outer limit. The agent's own check of 1,500 curved paths first showed 25 with a missing part; after the fix one dropped a sliver, which is intended.
- **Rounded corners (agent's own check):** a defect in the arcs when the tangent calculation does not converge is fixed; afterwards 5,393 paths with 17,529 corners and 4,625 path edits showed no failure.
- **Width profile (agent's own check):** 1,485 constant profiles equal the plain stroke, 860 of them dashed.

## 👥️ Edits by others while an operation runs

**Later step (main session, 2026-12-23):** the framework part was taken out of the shared batch after a review found gaps in the store changes. The features are mounted first with today's behaviour: any edit by anyone makes a running operation start over, up to 8 times. What follows applies only after the store changes are released.

Divide, trim, merge, crop, knife, shape builder and blob brush will refuse only if one of their own source layers changed, and place the result in the current document. They use the framework contract version 2 (`🔀️plan-import-rebase.md`, colour session) and the `🛂️sources` and `🔀️settle` modules (`🪡️path-operations.md`, main session). Our side is section D3 of `🧵️plan-regions.md`, to be adapted to contract version 3, which also brings a shared id index built over several turns. Nothing of it is compiled or run.

## 🗺️ Edit plans, in the order of application

1. `🧵️plan-regions.md`: pathfinder, select same, knife, shape builder, blob brush. Audited: every counted anchor matches once; its findings are corrected. Results are placed by `🧵️region-job/🧭️place` (12 pass in the hand check); a wrong transform for layers whose owner and anchor sit in different groups is fixed there. Sections A to D2 need nothing of the later framework contract; a search confirms it.
2. `🧵️plan-tools.md`: gradient and curvature tool, transform again, scale setting, anchors, measure, two fingers. Audited; the corrections from the audit are in. With exactly two layers selected, the inspector and the screen reader text give the distances without a pointer (`📏️pair-distances` in the properties panel); both displays use the bounds behind X, Y, width and height.
3. `🧵️plan-width-profile.md`: schema only, applied by the colour session in batch 4. Accepted by it.
4. `🧵️plan-corners.md`: schema, batch 5, applied by this session.
5. `🧵️plan-outlines.md`: one-sided offset (needs no schema change), live corners after batch 5, width tool after batch 4. Written as code except small remainders. Audited; the findings are corrected.

6. `🧵️plan-job-progress.md`: progress of running jobs. Part 1 has exact edits throughout and lands first in the shared plugin-framework batch (`🏁️after-clean-libraries.md`); part 2 (native app, raster trace, preparation of large drawings) comes after it. Part 3 (switching documents) is planned and corrected after a review: only operations marked as `abandonable` (long jobs) and unfinished gestures are cancelled; released gestures, typed values and repeats run to their end before the old document closes. Not proven: that a repeated edit reaches the store without the shell's effect pass. No hard memory bound for outgoing instances. Also planned: the switch no longer waits for operations, only for one save of the finished edits; the old instance ends in the background. The save writes the whole archive today (at most 16 MiB) and blocks the old document; planned is to skip it once every edit is stored (wait at most 10 seconds). A running save is never aborted; saves that have not started wait for the user's transfers. By reading, no storage path in use leaves a partial file. A document that was never kept is still written whole once, with progress and Cancel. A draw-only step was examined and dropped: draw has no body that shows only progress, so without the framework's repaint limit the canvas could repaint after every job step.

## 🧮️ Do all prepared edits fit together? (`check-all-plans.py`, 2026-12-23, about 01:20)

The script applies all prepared edits of the three sessions in memory, in the planned order, and writes nothing (an audit hook refuses writes). It says nothing about compiling.

- **All find texts match**, about 900 edits and more in `view-features`: regions, tools, outlines (Phase B) 52, job progress part 1 62, document switch 39; colour modules 3, raster encoders 9, EPS 30, export route 118, PDF import 44, colour interface 158, view mounts 9, export notices 56, step A 13, file streams 42; and the main session's scripts.
- **All lists are complete**, `view-features` included. Only the swatch panel and schema (schema batches) and what each list names under `open` are not covered.
- **Also checked after all edits:** items defined twice in one scope (Rust, TypeScript), identical lines in a row, balanced brackets. Two TypeScript files cannot be judged for brackets.
- **Line ends:** two files use CRLF (`🏪️store/…/📬️commit/🦀️.rs`, `🔌️plugin/♻️cancellation/🦀️.rs`). Whoever applies the edits must give inserted lines the line ends of the file; the prepared texts contain LF.
- **No duplicates:** no module, command, shortcut, tool, label, notice code or closed-list value is defined twice; every mounted file exists; every notice code used has a text; new commands are appended.
- **Fixed order:** ß spelling before regions, tools, outlines and PDF import; regions before tools; tools before the export route; EPS before the export route; export route before `bands` of the banded painter.
- **Condition:** WebP and GIF may be offered only once their encoders are paged and `covering_close_grant` exists.

Every find text is re-read before it is applied.

## ⌨️ New shortcuts (planned)

Knife `c`, shape builder `shift+m`, blob brush `shift+b`, gradient `g`, curvature `shift+c`, width `shift+w`, transform again `mod+alt+r`. Averaging anchors has none, because `mod+alt+j` opens the developer console in Chrome.

## 🤝️ Agreements with the other sessions

- Colour session: `widthProfile` in batch 4 with field order `paint?`, `swatch?`, `widthProfile?`; the two-finger contract is section 8.1 of `🧵️plan-tools.md`; the view uses the finger midpoints. If its camera module is mounted before the hook, the hook uses its bodies from `🔭️view-features-plan.md`.
- Main session: runs the TypeScript tests centrally. All test files of this session are on its list; `🤏️motion` and the gate of the job progress need their mount or an `include` line first.

## 🧪️ Repeating the hand check

The stand-in is kept outside the repository, in the shared notes folder (`paths-tools-handcheck/`). The tests themselves are ordinary `bun:test` files and run with `repo test-file` (`🤏️motion`: vitest).
