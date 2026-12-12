# FEM round-7 SLOW rows: cost classes, dominant cost, fixes (2026-12-11)

Scope: `🗑️generated/h1211c` (2D 45 SLOW, 3D 47 SLOW, 92 rows, 0 FAIL). Read-only analysis; no code edited, no budget touched. Inputs kept: `matrix-v3/slow-classify.mjs` (classes, counts, medians from `results.jsonl`) and `matrix-v3/slow-probe.mjs` (in-page timeline: pointer-up to first/last DOM mutation, long animation frames, worker turns with guest ms from `guestLeft - guestEntered`, CDP CPU profile, 3 runs per action). Probe outputs in `🗑️generated/slow/` (delete with the ticket).

## Method and caveats

- Probes ran on the live servers after the 12:05 republish (`attempts.log`: `published 12:05`), headless Chromium 1600x1000, dev React, machine shared with peers. The matrix rows are the OLD wasm (before 12:05), so app numbers below are an upper bound of "what the matrix would show now".
- Timing of the matrix run (reconstructed from the cumulative row ms ending at the `results.jsonl` mtime, +-3 min): 3D ran about 10:40-11:19 (so it was NOT under the 11:15-11:48 build, except its last rows `res.stability` 11:15, `role.viewer-editor` 11:17, `win.close`/`win.reset-panels` 11:18); 2D ran about 11:20-11:56, i.e. its shell, selection, utilities, gumball, edit, tree and act rows (11:20-11:48) ran UNDER the 4-core wasm build, only its `res.*` and later rows were quiet. The brief's "3D partly under the build" is the other way round per these timestamps. 2D `sel.*`/`tree.*`/`act.*` numbers are therefore load-inflated (evidence: 2D in-page pick now 322-351 ms against 577 ms in the matrix).
- Harness cost measured (probe `poll`, 3D): Playwright `x.selection()` = 255-265 ms per call, `x.isPressed()` = 31 ms, `ensureInsp()` asks 8 side panels = about 250 ms, `x.tabs()` 2 ms. One `loadKeys` scan of the tree (7 scrolls + `evaluateAll`, used by `act.add*Load` verification) = 1.4-2.2 s. Any row whose "effect" is a `until(...)` poll over these is quantised by them.

## Summary (ordered by rows)

| class | rows (2D/3D) | median ms (budget) | real app time (in-page) | verdict |
| --- | --- | --- | --- | --- |
| S canvas selection gestures | 21 (14/7) | 838 (300) | pick 322-351 ms 2D, 334-526 ms 3D; empty click 2D 700-800 ms | app (guest pointer pipeline, sequential gesture commands) + 2D load |
| T tree-row selection (and inspection-panel) | 20 (10/10) | 1040 (300) | 335-390 ms 3D (first 872) | mostly harness poll, residual app = pick pipeline |
| P pure-UI opens (panels, groups, option toggles, windows) | 20 (8/12) | 450 (300/500) | first open 450-900 ms, warm 230-630 ms | main thread dev React + first-open guest turns |
| R results playback | 13 (6/7) | 1028 (500) | step 420-820 ms | 9 of 13 harness interval, step rows app |
| E edits, delete, history, undo, stability | 9 (4/5) | 1770 (1500, 300) | 3D node edit 0.55-0.9 s | harness re-read; undo budget mismatch |
| A palette actions | 8 (3/5) | 2300 (1500) | loads: guest 650 ms | harness verify scan (loads); translate/rotate unprofiled |
| O role switch | 1 (0/1) | 2059 (1500) | 1.9-3.4 s | genuine app: 4 big guest turns |

## Class S: canvas selection gestures (21 rows)

Rows 2D: `util.direct-click` 641, `util.hover-highlight` 492, `sel.click-replace` 577, `shift-additive` 665, `ctrl-subtractive` 656, `shift-ctrl-invertive` 1271, `empty-click` 1916, `mode-selective` 591, `mode-additive` 1160, `mode-subtractive` 1146, `mode-invertive` 1151, `marquee` 1206, `marquee-tiny` 1466, `lasso` 1580. Rows 3D: `click-replace` 473, `shift-additive` 736, `ctrl-subtractive` 1164, `shift-ctrl-invertive` 838, `empty-click` 492, `marquee` 770, `marquee-tiny` 964.

| subclass | rows | median ms | dominant cost (evidence) | proposed fix | expected gain |
| --- | --- | --- | --- | --- | --- |
| S1 single pick, one modifier | 2D 6, 3D 5 | 656 | pick pipeline: probe `pick` 2D up-to-shown 322/351 ms, guest turns 85+150 ms (guestSum 357), 119 turns; 3D 334-526 ms, `Worker.onmessage` handlers plus LOAF 333-381 ms. The matrix 2D value 577 was old wasm under the build. `fem-pick-latency` open items: 2D `canvas-gesture::pointer_up` no-op release refresh (430 ms) and the view-cache miss | Rust: `canvas-gesture` `pointer_up` returns `Emit::default()` when `!gesture.tracking && !cancelled`; hub-fem law for the exact browser `canvasPointerDown/Up` pages (`⚛️reactor/🪟️surfaces`, `custody/🛂️manifest` view cache); skip republishing unchanged surfaces | 2D 330 to 250-300 ms, rows near budget become PASS |
| S2 empty click | 2D 1, 3D 1 | 1204 | 2D: 4 guest turns 57+142+76+102 ms (guestSum 484-540), DOM change only at 700-775 ms; the matrix 1916 adds the `selection()` poll quantum (260 ms) and build load. 3D 492 vs in-page quiet by 170-580 ms | same pipeline: clear-selection command should not run the retained re-publication (`refresh.sections`, 4 turns, 410 ms per pick report) | 2D 750 to about 350 ms |
| S3 modes (selective/additive/subtractive/invertive) | 2D 4 | 1148 | `effectMs` is the max over several picks plus a mode switch command; each step is a full pick (~350 ms) plus `setSelectionMode` command turns; the first effect already exceeds 1 s because the check's last pick is measured behind a mode change | fix S1; measure per pick, not max; the mode command should be cached in the gesture lane | to ~400 ms per step |
| S4 drag selections (marquee, marquee-tiny, lasso) | 2D 3, 3D 2 | 1206 | gesture lane sends one command at a time and waits for the previous command's whole settle (pick report, 2D `canvasPointerUp` only at 453 ms); a lasso has 5 samples, so 5 sequential turn chains | coalesce pointer-move samples of one drag into one command (gesture lane in `ShellHost` request transport, `📬️request-transport`), only pointer-up carries the full path | 2D lasso 1580 to ~500 ms |
| S5 hover highlight | 2D 1 | 492 | hover command round trip + viewport 180 px redraw, under build load | S1 | to ~300 ms |

Budget flags S: `selection` 300 ms is the same bar as a pick and is a fair target, but modes and drags (S3, S4) are multi-command interactions held to the single-pick bar; the matrix `effectMs` is the max over steps (`Ctx.lat` pushes every step; `effectMs()` = `Math.max`), so a 4-step check cannot beat 4x a single step. `budgets.mjs: BUDGET_MS.selection`, `lib.mjs: Ctx.effectMs`.

## Class T: tree-row selection and the inspection-panel row (20 rows)

2D: `tree.select-node` 937, `element` 550, `region` 524, `support` 708, `loadCase` 1198, `loadNodal` 1009, `combination` 1070, `material` 972, `section` 862, `shell.inspection-panel` 971. 3D: node 1445, element 949, solid 991, support 1152, loadCase 1673, loadNodal 1435, combination 1662, material 1488, section 1320, `shell.inspection-panel` 1181.

| dominant cost | evidence | proposed fix | expected gain |
| --- | --- | --- | --- |
| Harness quantisation: `selectRow` (`lib.mjs`) measures `until(accepts, 15000, 40)` where `accepts` calls `selection()` (260 ms per call) and `ensureInsp` (8x `isPressed`, 250 ms); then waits for inspection inputs. In-page truth (`__sel`, MutationObserver, probe `tree-node`, 3D): 872 ms first, then 390 and 335 ms. Row times grow with entity form size (loadCase 1673) exactly as the poll count does | switch `selectRow` to the page clock like `pickAt` already does: `window.__sel.arm()` before `row.click`, report `shown - up`; keep `accepts` for pass/fail only (measurement source change, not a budget change) | rows reported 335-390 ms in 3D (2D likely 330-400); still 10-20 rows marginally above 300 ms, so app-side S1 fix needed to turn them PASS |
| Residual app cost = pick pipeline (guest turns 206 ms guestSum, LOAF 317-362 ms in 3D, `performWorkOnRoot` tree remount of 60 rows) | probe `tree-node`: 126-130 turns, bigMut 299-993 ms; `fem-selection-render-cost`: 57 ms dev tree mount | S1 fixes; plus production React for the matrix (see P) | to ~250-300 ms |

Budget flag: `tree` 300 ms is the same as a pick (correct as a target) but `shell.inspection-panel` is named a panel open and measured as a selection (`observed: select ok=true in 971 ms`), so it belongs to selection semantics, budget fine.

## Class P: pure-UI opens (20 rows)

2D: `shell.artifact-panel` 338, `history-panel` 494, `settings-panel` 456, `command-menu` 353, `tree.groups-expand` 475, `util.option-move/scale-axes/uniform-scale` 345/335/316. 3D: artifact 442, results-panel 451, history 449, settings 509, command-menu 463, groups-expand 536, option-move/rotate/scale-axes/uniform-scale 452/369/325/371, `win.close` 646, `win.reset-panels` 1224 (budget 500).

| dominant cost | evidence | proposed fix | expected gain |
| --- | --- | --- | --- |
| Main thread, dev React: first open of a panel = one long animation frame of 200-321 ms (blocking 150-260) right after the click, then 4-6 frames of 55-115 ms (loafSum 630-900 ms); CPU profile: `exports.jsx/jsxs/jsxDEVImpl` (React dev) 125+35+24+19 ms, `getBoundingClientRect` forced layout 55-117 ms, `removeChild` 28-41 ms, `(program)` 500-900 ms (style/layout/paint in software GL) | measure the matrix against a production React build (`matrix-v3/serve-prod-react.sh` exists); `useLayoutEffect` reads in `WindowChrome/shared-border.ts` `commit` and `Tree/value-controls/fit` (already read-before-write, `getBoundingClientRect` remains 55-117 ms) | prod React typically 3-5x cheaper for jsx; expect 450 to ~150-250 ms |
| First-open guest turns: settings first open has guest turns of 223 and 140 ms (guestSum 402-422 ms over 69-75 turns), warm opens 87-124 ms. A pure-UI panel should not need a guest round trip of 360 ms | probe `settings` (3D and 2D, runs 0 vs 1-2: bigMut 1033-1631 ms first against 234-585 ms warm) | return the panel body with the first surface publication (`🏛️ShellHost/🔁️contributions-refresh`, `refresh.sections`): pre-publish bodies of Settings/History/Command at boot or on idle so the first open mounts a cached body; avoid the surface-mount turn | first open 450-900 to ~300 ms |
| Utility option toggles (`util.option-*`) include a screenshot-hash image poll subtracted only once by `Ctx.fx(...-imgProbeMs)` | rows 316-452 ms, `imageChanged` verification, `Ctx.probeCost` | fine once P is fixed; no separate action | follows P |
| `win.reset-panels` 1224 (3D): recreates the Results window (WebGL canvas, surface mount, sections) and `win.close` 646 ran at 11:17-11:18 under the build | not probed | warm results view; reuse the closed window's GL context | ~-500 ms |

Budget flags: `shell` 300 ms and `utilities` 300 ms are "pure UI" budgets applied against the dev React build in software GL; a dev React frame alone costs 200-320 ms, so the budget cannot be met without a prod build or pre-mounting, i.e. the budget describes production but the matrix measures development (`budgets.mjs` docstring: "Pure UI 300 ms"). `windows` 500 ms for `win.reset-panels`: creating a Results window with a WebGL view is not pure UI; the 500 looks tight for that operation (do not loosen, but consider a distinct id for creation vs close).

## Class R: results playback (13 rows)

2D: `res.step-forward` 969, `step-back` 590, `play-pause` 845, `space-toggle` 2531, `speed` 1425, `phase` 839. 3D: `step-forward` 1194, `step-back` 592, `play-pause` 1524, `readouts` 854, `space-toggle` 1028, `speed` 2026, `phase` 1910.

| subclass | rows | median ms | dominant cost (evidence) | proposed fix | expected gain |
| --- | --- | --- | --- | --- | --- |
| R1 wrong interval (harness) | 2D `space-toggle`, `speed`, `phase`; 3D `space-toggle`, `readouts`, `speed`, `phase`, `play-pause` = 8 | 1425 | `res.phase` 3D: "imageChanged after 76 ms" yet effect 1910: `x.lat(Date.now()-t)` starts before `setField`, which for a slider without an input steps ArrowUp/ArrowDown with a 100 ms `until` per step (`lib.mjs: setField`); `res.speed` "landed 215/331 ms" yet effect 1425/2026 (same `setField`); 2D `space-toggle` 2531: `playing()` samples 3 x `waitForTimeout(700)` = 2.1 s (`checks-results.mjs: playing`) inside `settlePlayback`; 3D `space-toggle`/`readouts` 1028/854: `settlePlayback` polls every 400 ms with a caption read | start the clock after `setField` returns or use an in-page observer on the readout/canvas for the first change; for playback "started" use the caption `▶` or a canvas-diff probe at 40 ms in 2D too | these 8 rows fall to the in-page 200-400 ms region |
| R2 step rows (app) | 2D 2, 3D 2 (`step-forward`, `step-back`) | 969 / 590 / 1194 / 592 | probe `step` (2D, quiet): guest turn of 234-312 ms (big turn at 321-372 ms), LOAF total 520-660 ms, last DOM change 421-822 ms; `step-forward` 3D 1194 includes cold first frame (matrix 11:12, results window fresh) | prepare the next frame during playback idle / cache solved phase frames: `Results` frame packet in `⚛️reactor/🪟️surfaces` should be a cached sample, not a 234-312 ms guest turn; prod React for the commit | 2D 970 to ~400; budget 500 attainable |
| R3 `play-pause` 3D 1524, 2D 845 | included in R1 | `x.changed` polls a screenshot hash per 30 ms in software GL (screenshot 100+ ms, `imgProbeMs` subtracted once) | same as R1 | follows R1 |

Budget flag: `playback` 500 ms for `res.speed`/`res.phase` is a slider edit interaction (a settings edit, not a first frame): the interval measured is the harness stepping, not the app; budget definition fine for step/play but the interval definition is wrong. Cited: `checks-results.mjs: res.speed` (`x.lat` after `setField`), `res.phase` (`x.fx(Date.now()-t)` before `setField`).

## Class E: edits, delete, history, undo, stability (9 rows)

3D: `edit.node-y` 1839, `node-z` 1958, `material-g` 2095, `solid-height` 1519 (budget 1500), `res.stability` 1947 (1500). 2D: `del.key-canvas` 1770, `del.backspace-canvas` 1623, `hist.buttons` 1661 (1500), `gumball.undo-step` 786 (budget 300).

| dominant cost | evidence | proposed fix | expected gain |
| --- | --- | --- | --- |
| 3D edits: harness document re-read. `editField` (`lib.mjs`) waits for `docRead` (toSummary, `selectRow`, `field`) polls; observed "document re-read equal after 6453 ms", `material-g` subtracts a "reselect baseline 2743 ms" (noisy). In-page truth (probe `edit`, 3D): value visible 390-630 ms, guestSum 483-589 ms (turns 150-160 of which 4-5 big 70-124 ms), last DOM change 855-1394 ms | measure the edit with an in-page observer on the document witness (inspection value + History command count) instead of re-select polling; keep the doc re-read for correctness | 3D 1.8-2.1 s to ~0.9 s, all 4 rows PASS |
| 2D delete/history/undo: unprofiled (probe `del` did not select an entity); same verification family: entity count by full tree text poll, `hist.buttons` effect = max of Undo 1661 and Redo 1425 | quiet-time numbers only from the matrix, ran 11:28-11:50 under the build (2D) | in-page observer on History command count; re-measure after the 12:05 wasm | unknown, likely -30 to -50 percent |
| `gumball.undo-step` 786 ms vs 300 | the row's own text: "commands 26 -> 0 (431 ms); image reverted after 849 ms" = an Undo command (guest turn, rebuild) | budget flag below | |
| `res.stability` 1947 | max over six edit/undo cycles ("0:true/3 ... 5:true/9"), ran 11:15 under the build start | as edits | |

Budget flags: `gumball.undo-step` has area `utilities` (300 ms, from `BUDGET_MS.utilities`) although it is an Undo of a document command, exactly what `hist.buttons` (history, 1500 ms) measures; the 300 looks wrong for the operation (fix is in the check's area/`interactiveMs`, by the owner, not loosened here). `delete` 1500 ms with `entities 36 -> 33 (1759 ms)` after a canvas key press is plausible as a budget (command plus resolve).

## Class A: palette actions (8 rows)

2D: `act.addNodalLoad` 2307, `addMemberUdl` 2197, `addAreaLoad` 2292. 3D: `addNodalLoad` 2950, `addMemberUdl` 2520, `addAreaLoad` 2466, `translateSelection` 1812, `rotateSelection` 1810 (all budget 1500).

| dominant cost | evidence | proposed fix | expected gain |
| --- | --- | --- | --- |
| Verification scan (6 rows): `act.add*Load` verify = `newLoad.post` = `loadKeys` (`checks-model.mjs`: 7 `scrollTree` + `evaluateAll`), 1.4-2.2 s per poll (probe `scan`, 3 runs 2166/1441/1401 ms). The matrix effect = at least one poll after the command. App side (probe `act`, 3D): guestSum 645-670 ms over 206 turns, big turns 114+107 ms, last DOM change about 3.8 s only because the probe waits 4 s; the same check family `act.addNode` (verify `groupCount`, cheap) is 850 ms PASS | replace `loadKeys` polling by an in-page MutationObserver on the Artifact tree that resolves when a new `Load` row text appears (or expand only the target case); `lib.mjs: performVerb` `until(verify.post, timeout, 50)` is then at the page clock | 2.3-2.9 s to about 0.9-1.1 s, 6 rows PASS |
| `translateSelection`/`rotateSelection` 3D (2 rows): verify = image changed through screenshot hash polls (100+ ms each in software GL) plus guest command | 1812/1810 vs 2D translate 1044 PASS; execute 2224 ms; not profiled | in-page canvas-diff via `readPixels`/`captureStream` instead of screenshots, or the History command count witness | ~1.8 s to ~1.0 s |

Budget flag: none; 1500 ms is right for a command; the verification, not the budget, is wrong.

## Class O: role switch (1 row)

`3d.role.viewer-editor` 2059 (budget 1500, 2D 1372 PASS). Probe `role` (both apps, 3 runs): the first effect of the click is a chain of 3-4 big guest turns, 3D 410+284+469+318 ms, 2D 574+284+429+749 ms (guestSum 1.3-2.2 s) with main-thread LOAF 0.8-1.6 s and last DOM change 1.9-3.5 s. The role switch republishes all windows and panels (`windowUiHeads`, `refresh.sections`) in sequence. 3D matrix row ran 11:17 under the build start, so 2059 is inflated somewhat, but the quiet probe is not faster.

| proposed fix | expected gain |
| --- | --- |
| guest: apply the role as a single publication (windows and panels in one turn), not per surface; skip rebuilding surfaces that are role-independent (`🏛️ShellHost/🔁️contributions-refresh/🟦️.ts`, role handler in the shell guest; confirm with `semio.hop` trace of `setRole`) | 3D 2059 to about 1000-1200 ms |

Budget flag: 1500 ms for the role switch is attainable only after the fix; the switch does legitimate re-layout (hides Inspection and Results), so 1500 is not wrong.

## Order of work (rows fixed per change)

1. Harness measurement sources (no budgets touched): `selectRow` page clock (20 rows T, residual app), playback `setField`/`playing`/`settlePlayback` interval (8 rows R1), `loadKeys` observer (6 rows A), edit/doc re-read witness (4 rows E). Roughly 38 rows move to the real number; about 25 of them become PASS.
2. Rust pick pipeline (S1, S2, S4, S5, T residual): `canvas-gesture::pointer_up` no-op, view cache, gesture coalescing; reaches roughly 21+20 rows, makes 2D picks 330 to 250-300 ms.
3. Prod React for the matrix and pre-published panel bodies (P, 20 rows).
4. Role switch single publication (O) and step frame cache (R2).

Budget flags in one list (none loosened): `gumball.undo-step` area `utilities` 300 should be a history-class budget; `res.speed`/`res.phase`/`res.space-toggle` measure the harness interval (budget 500 is right for the app interval); `win.reset-panels` 500 for a window creation looks tight; shell/utilities 300 describe a prod build but are measured on dev React; `selection` 300 applied to the max over multi-step gestures (S3/S4).

CLASSIFIED
