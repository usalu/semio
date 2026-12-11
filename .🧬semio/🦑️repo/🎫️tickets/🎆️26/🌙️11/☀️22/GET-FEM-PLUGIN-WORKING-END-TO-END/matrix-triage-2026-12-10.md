# Matrix triage of the optimized-build run h1210a (2026-12-10)

Run: `🗑️generated/h1210a/<app>/results.jsonl` (2d 186 rows: 7 FAIL; 3d 211: 3 FAIL; viewer2d 1; viewer3d 2). Re-verified with `node run.mjs <app> --only ...` on 6086-6089 (headless, software GL, wasm rebuild running).

| id | verdict | cause | fix | status |
| --- | --- | --- | --- | --- |
| 2d.util.transform-gumball | HARNESS | Not a gumball regression. The new `cam.turns` check (camera middle drag + wheel, runs just before) leaves the 2D view panned and zoomed; `nodeA` (520,402) then misses the ridge (it sits at 584,411 in the shot), so nothing is picked and no gumball is drawn (19 red pixels = stray). Run alone on the same build: pick=true, 360 red pixels, options present. 2D gumball renders and picks. | `cam.turns` gets `after: needsReload` in 2D (as `util.pan` and `util.wheel-zoom` already have). | verified: PASS (effect 289/300 ms) |
| 2d.util.option-move / -rotate / -scale-axes / -uniform-scale | HARNESS (+ app latency) | Same root cause: no gumball in the shifted view, so the "75 pixels" were noise. With the reload they uncheck and restore correctly (1535 -> 799/1400/1247/1252 -> 1535). | same fix | verified: logic PASS, rows are SLOW (774-1208 ms vs 300 ms). That is the pre-existing option-toggle latency (checkbox command, host round trip), not a regression; open as APP latency. |
| 2d.edit.load-area-pressure | HARNESS | Same pattern as load-nodal-node: the row text is the value (`800 Pa @ r1`), so the re-read by the old text finds no row after the edit. | `rowAfter` for 2D: `^<value> Pa @ r1` (`checks-model.mjs`). | verified: value 800 -> 1800 read back; row is SLOW (1816/1500 ms, document witness; app latency of an area-load edit) |
| 2d.win.focus | HARNESS | The tab removal and the wider view were correct (1 -> 0, 800 -> 1600); `drawn()` counted colors in the fixed pre-focus `modelClip` (x 320-790), where the structure no longer is after Focus (it moved to x 840-1080) -> 3 colors. | colors measured over the Model view box after focus. | verified: PASS (191 ms, colors 103) |
| 3d.ckp.commit-noop | HARNESS (2 defects) | (1) `/s+/` instead of `/\s+/` in the row-text normalizer and the aria-describedby split: it stripped every "s" ("fir t."), making the text unreliable. (2) "commands before == after" counted UI panel commands that the harness itself creates (Switch Panel Tab, Toggle Panel: 7 -> 22) and not checkpoints. | `\s`; assertion = document (non-Panel) command count unchanged and Checkout Checkpoint enablement unchanged; the observed text now lists each part. | verified: PASS (twice) |
| 3d.inspect.select-cap | HARNESS (design change) | The reference is a windowed picker above 32 targets (tree item `Node <current>`, options `...node.option.<id>`), no select any more. Old check looked for a combobox. | Rewritten: open the picker, scroll the window, collect option ids until all 63 House nodes are reached, pick the last, verify the row shows it and it is kept after reselecting another support and back. `effectMs` bug fixed (it included the reselect). | verified: PASS (opened 523-692 ms, picked in 1395 ms of 1500 ms budget; 1.4-1.9 s under rebuild load, watch for SLOW) |
| viewer2d.viewer.drag-camera (left) | HARNESS | Gate `max <= 100 ms and longest long task <= 50 ms` counted browser/GL time: 61 ms, 1 long task, p95 35. | New criteria (below). | verified: PASS (p95 20, max 40, app script 0 ms) |
| viewer3d.viewer.drag-camera (left), viewer3d.viewer.pan-and-left-orbit | HARNESS | Same: max 97-102 ms, 2-3 long tasks, p95 44, all in the software GL commit. LoAF detail over 3 rounds x 3 buttons: app script at most 26 ms, the long frames are `render` time (renderStart - start 50-72 ms) with no script. | New criteria. | verified: PASS (p95 38-40, max 43-73, app script 0-5 ms) |
| 3d.cam.orbit-left | APP BUG (editor, open) | After the criteria fix it still fails and the failure is real app time: `performWorkUntilDeadline` (React scheduler render of the shell after the press, 47-83 ms), `release` in World3dHost (72 ms) + `dispatchDiscreteEvent`, `commit@shared-border.ts` 5-14 ms. App script 59-72 ms > 50 ms, 1-2 long tasks, max gap 169 ms; p95 36-51 ms is fine. This is open finding 1 and 2 of `fem-camera-latency-2026-12-09.md` (shell re-render and window chrome layout on press/release of the gesture in the editor). The viewers do not have it. | Not fixed: needs profiling of the editor shell re-render (inspection TreeItem x N, window chrome) on `cameraNavigating`; no cheap local change found. Criteria intentionally not loosened. | OPEN (FAIL: app script 59 ms, gate 50 ms) |

## New camera criteria (`budgets.mjs`, `lib.mjs`, `cam-probe.mjs`)

- `CAMERA_P95_MS = 80`: 95th percentile of the frame gaps (sustained smoothness; measured 20-61 ms).
- `CAMERA_STALL_MS = 250`: hard stop for one gap (headless software GL stalls reach 100-180 ms outside app code).
- `CAMERA_LONG_TASK_MS = 50` now applies to app script time per animation frame: sum of `long-animation-frame` script durations (falls back to long tasks when LoAF is unavailable). Browser commit and GL time are not counted.
- Observed text now prints `app script N ms max`; `CAMERA_JANK_MS` removed (replaced). `cam.turns` uses the same app-script measure.

## Changes

- `matrix-v3/checks-core.mjs`: `cam.turns` reload after (2D), `win.focus` clip, `ckp.commit-noop` (regex, assertion), `inspect.select-cap` (picker).
- `matrix-v3/checks-model.mjs`: `load-area-pressure` rowAfter.
- `matrix-v3/budgets.mjs`, `matrix-v3/lib.mjs`, `matrix-v3/cam-probe.mjs`: camera criteria and LoAF stats.
- Added `matrix-v3/cam-loaf.mjs` (drag gestures with LoAF script detail), `matrix-v3/sc-probe.mjs` (picker DOM dump), `🗑️generated/verify.sh`.

No Rust or wasm change. No native cargo run; `C:\t\tr` was not created.

## Notes

- The tool in this environment drops one backslash from a doubled one in heredoc edits; I verified the `\s` regexes by reading them back.
- The 3D re-run hit a boot hang once while 6087 was restarted by the coordinator; the retry after the restart passed boot.
- `checks-core.mjs` was rewritten through a script and now has LF endings; it showed CRLF to `file` earlier.
