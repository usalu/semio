# FEM harness: every check times the app, not the harness (2026-12-11)

Ticket `26/11/22/GET-FEM-PLUGIN-WORKING-END-TO-END`. No budget was changed. Baseline is `🗑️generated/h1211c` (92 SLOW rows). New data: `🗑️generated/fx-run` (full 2D + 3D run, production React, round-8 wasm) plus targeted reruns after probe-spec fixes (`fx-smoke/vf-2d`, `vf-3d`, `vf3`, `vf3-3d`, `lang-*`), merged into `🗑️generated/fx-merged` by `matrix-v3/fx-merge.mjs`; the table is `fx-compare.mjs h1211c fx-merged` (kept in `fx-merged/compare.md`).

## 1. The primitive (`matrix-v3/effect-probe.mjs`)

One in-page probe, `window.__fx`, installed as a context init script (it replaces `installSelProbe`/`__sel`):

- `arm(spec, { from })` right before the input; the spec is a declarative, serialisable predicate evaluated in the page on every DOM mutation (MutationObserver) and, for canvas effects, on animation frames. Keys: `pressed`, `text`/`appears`/`gone` (visible text), `exists`, `treeText`, `metric` (`groupCount`, `count`, `rows`, `summarySum`, `selN`, compared with `eq/gt/gte/lt/lte` to a number, `"base"` or `{base: delta}`), `sel` (Inspection selection: `picked`, `summary`, counts), `changed`, `field`, `checked`, `newRow`, `drew` (first large-canvas draw after the input, via the existing camera probe), `any` (OR). Keys are ANDed. Everything is compared with the page state at the FIRST INPUT after arming, so changes before the input never count.
- Result: `ms` = `performance.now()` of the first matching paint (the animation frame after the mutation or draw that satisfied the spec; a 250 ms timer is the hidden-page fallback) minus the input event timestamp (`from`: `release` default = first pointerup/keydown/click/input/change/wheel, `key`, `down`, `move`, `any`). `matchMs` and `downMs` are reported next to it.
- Harness side (`lib.mjs`): `effect()`, `fxArm/fxAfter/fxWait`, `record(probe, step, harnessMs)`, `timed(..., { fx })`. Timing is read first; the verification (the old polls and screenshot hashes) runs AFTER the probe fired, so it can no longer perturb or quantise the number. If a probe stays silent the row records the harness clock and its step is labelled `(harness clock, probe did not fire)` (or `no probe spec`), so unconverted/blind rows are visible, never silent.
- Per step: `Ctx.lat(ms, step)` keeps every step; the gate stays the max, `run.mjs` prints and stores `effectStep` and `steps[]`, and `judge` says `first effect X ms > budget Y ms (step: ...)`. 300 ms applies to the first effect of one interaction: modes report `mode switch` and each `click B` separately, marquee/lasso/tiny report the release, sliders report the first key step.
- Unit tests: `effect-probe.test.mjs` (vitest, jsdom, `fx-vitest.config.mjs`), 8 of 8 pass: page-clock delay (not a polling interval), pre-input matches ignored, not fired on timeout, anchors, declarative spec, `appears`, Inspection selection, canvas draw time via camera probe. Third-party reference for the numbers: the same latency was cross-read with Chromium's own `long-animation-frame`/event timestamps in the earlier selection probes (`fem-host-turn-overhead-2026-12-10.md`); the jsdom test uses the DOM `MutationObserver` as the independent implementation.

Where it is used: tree-row selection (`selectRow`), `pickAt`, shift/ctrl/invertive/empty/mode/marquee/lasso/tiny gestures, hover, panel and window opens (content readiness, not the aria-pressed flip: Results/Settings re-mount their button so a tagged `pressed` is lost), role switch, group expands, utilities/radios, results (Source/Mode/Index/Scale/counts: pending caption or first draw; Step/Play/Space/Phase: first draw; Speed: the slider's own committed `aria-valuenow`), edits (`editField`: tree text change, pending caption or first draw after Enter; the document re-read is verification only and no longer subtracts a baseline), delete/history/undo (group counts, summary sum, row counts), palette actions (`verify.fx` per verb; `measure:false` for preconditions so an `addNode` set-up no longer gates a history row), language switch, example list.

## 2. React build served

The live 6086/6087 servers served DEVELOPMENT React (`native-fem2d/deps/react-dom_client.js` contained `react-dom-client.development`). Fix: `native-fem-dev.sh` (both ticket copies; `fem-wasm-pipeline.sh` calls the `$D` one and was not touched) now exports `NODE_ENV=production` and uses its own optimizer cache `native-<v>-prodreact` for `serve2d`/`serve3d`. Servers restarted through that script with no `run.mjs` running; `native-fem2d-prodreact/deps/react-dom_client.js` has 0 development markers. The pipeline republish at 13:49 (round-8 wasm) kept this serve path. Effect: panel opens went from 338-509 ms to 79-240 ms (class P below).

## 3. Result

Load: 92 samples over the full run, average CPU 53 percent, a Rust agent building (cargo/rustc running) in 75 of 92 samples, so all picks and drags are measured under load. The first full run was cut off by a reboot at 13:05 (aborted run kept as `fx-run-bootbroken`/`load-aborted.log`), a peer's half-finished TS edit (`sceneOverlayLaneText`/`sceneOverlayLaneWire` missing exports) broke boot twice (runs waited via `fx-run-when-booting.sh`).

Totals: before PASS 301 / SLOW 92 / SKIP 2; after PASS 326 / SLOW 53 / FAIL 6 / SKIP 2.

| class | rows | SLOW before | SLOW after | PASS after | FAIL after | median ms before | median ms after |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A palette actions | 8 | 8 | 0 | 8 | 0 | 2300 | 628 |
| E edits/delete/history/undo | 10 | 9 | 1 | 9 | 0 | 1716 | 278 |
| O role switch | 2 | 1 | 1 | 1 | 0 | 1716 | 1664 |
| P pure-UI opens | 21 | 20 | 5 | 13 | 3 | 449 | 177 |
| R results playback | 13 | 13 | 9 | 4 | 0 | 1028 | 735 |
| S canvas selection | 21 | 21 | 17 | 4 | 0 | 838 | 377 |
| T tree-row selection | 20 | 20 | 20 | 0 | 0 | 1040 | 630 |


Reading: classes A, E, P are now mostly PASS (the harness was the cost). The remaining SLOW rows are the app, now measured honestly on the page clock under production React: canvas picks 283-370 ms (budget 300; click-replace 294 PASS), drags/marquee 440-770 ms, empty click 419-462 ms; tree-row selection 312-840 ms (the Inspection form of the entity, bigger forms are slower, 3D loadCase 840); playback first frame 500-990 ms (`Step +`, `Play`, `Phase`: first canvas draw after the input); role switch 2D 1911 ms; 3D gumball option toggles 368-545 ms; `3d.gumball.undo-step` 305 ms. These need the Rust/guest pick pipeline fixes of `fem-slow-classes-2026-12-11.md` (S1, S4, R2, O), not harness changes.

Open items, not harness-owned or not explained:
- `2d.util.transform-gumball` and `2d.util.option-*` FAIL (gumball pixels 82 -> 82, redPixels 0): another agent is on them.
- `3d.io.import-archive` FAIL and `3d.view.per-window-state` boot-hang in the run: not touched by the probe (import/camera rows were not converted); not investigated.
- `2d.act.addBar` FAILed once in the full run (no element added, 80 s) but passes alone, after the element edit rows, and in the `tree,actions` order rerun; not reproduced, no harness difference found (same args, same verification; the probe only arms and reads), so treated as an unreproduced app/state flake.
- Rows without a probe spec still use the harness clock and say so in their step (`no probe spec`: setSelfWeight, setAnalysisSettings, setActiveExample, mesh-capacity/ghost refusals; hundreds of ms or less, none gating).
- The slider rows measure the first key step only; the remaining steps of a multi-step slider drag are not timed (each is another interaction; the first effect is what the budget names).
- The merged table overlays targeted reruns (probe-spec fixes for 10 rows: group expands, window reset/close, load-row delete, granularity, language) on the single full run; those rows were not re-run inside one continuous sequence.

## 4. Row table (baseline SLOW rows plus new SLOW rows; `page clock` = probe fired)

| row | budget | before | after | gating step after | probe |
| --- | --- | --- | --- | --- | --- |
| 2d.act.addAreaLoad | 1500 | SLOW 2292 | PASS 682 | palette addAreaLoad | page clock |
| 2d.act.addMemberUdl | 1500 | SLOW 2197 | PASS 615 | palette addMemberUdl | page clock |
| 2d.act.addNodalLoad | 1500 | SLOW 2307 | PASS 529 | palette addNodalLoad | page clock |
| 3d.act.addAreaLoad | 1500 | SLOW 2466 | PASS 633 | palette addAreaLoad | page clock |
| 3d.act.addMemberUdl | 1500 | SLOW 2520 | PASS 668 | palette addMemberUdl | page clock |
| 3d.act.addNodalLoad | 1500 | SLOW 2950 | PASS 524 | palette addNodalLoad | page clock |
| 3d.act.rotateSelection | 1500 | SLOW 1810 | PASS 622 | palette rotateSelection | page clock |
| 3d.act.translateSelection | 1500 | SLOW 1812 | PASS 653 | palette translateSelection | page clock |
| 2d.del.backspace-canvas | 1500 | SLOW 1623 | PASS 691 | delete | page clock |
| 2d.del.key-canvas | 1500 | SLOW 1770 | PASS 759 | delete | page clock |
| 2d.gumball.undo-step | 300 | SLOW 786 | PASS 251 | undo (Ctrl+Z) | page clock |
| 2d.hist.buttons | 1500 | SLOW 1661 | PASS 755 | Undo button | page clock |
| 3d.edit.material-g | 1500 | SLOW 2095 | PASS 218 | edit Shear Modulus | page clock |
| 3d.edit.node-y | 1500 | SLOW 1839 | PASS 210 | edit Y | page clock |
| 3d.edit.node-z | 1500 | SLOW 1958 | PASS 247 | edit Z | page clock |
| 3d.edit.solid-height | 1500 | SLOW 1519 | PASS 452 | edit Height | page clock |
| 3d.gumball.undo-step | 300 | PASS 27 | SLOW 305 | undo (Ctrl+Z) | page clock |
| 3d.res.stability | 1500 | SLOW 1947 | PASS 225 | edit X | page clock |
| 2d.role.viewer-editor | 1500 | PASS 1372 | SLOW 1911 | switch to Viewer | page clock |
| 3d.role.viewer-editor | 1500 | SLOW 2059 | PASS 1416 | switch to Viewer | page clock |
| 2d.shell.artifact-panel | 300 | SLOW 338 | PASS 121 | open Artifact | page clock |
| 2d.shell.command-menu | 300 | SLOW 353 | PASS 79 | open Command | page clock |
| 2d.shell.history-panel | 300 | SLOW 494 | PASS 126 | open History | page clock |
| 2d.shell.settings-panel | 300 | SLOW 456 | PASS 95 | open Settings | page clock |
| 2d.tree.groups-expand | 300 | SLOW 475 | PASS 191 | expand Sections | page clock |
| 2d.util.option-move | 300 | SLOW 345 | FAIL - |  | - |
| 2d.util.option-scale-axes | 300 | SLOW 335 | FAIL - |  | - |
| 2d.util.option-uniform-scale | 300 | SLOW 316 | FAIL - |  | - |
| 3d.shell.artifact-panel | 300 | SLOW 442 | PASS 202 | open Artifact | page clock |
| 3d.shell.command-menu | 300 | SLOW 463 | PASS 126 | open Command | page clock |
| 3d.shell.history-panel | 300 | SLOW 449 | PASS 162 | open History | page clock |
| 3d.shell.results-panel | 300 | SLOW 451 | PASS 145 | open Results | page clock |
| 3d.shell.settings-panel | 300 | SLOW 509 | PASS 128 | open Settings | page clock |
| 3d.tree.groups-expand | 300 | SLOW 536 | PASS 240 | expand Materials | page clock |
| 3d.util.option-move | 300 | SLOW 452 | SLOW 533 | uncheck Move | page clock |
| 3d.util.option-move-planes | 300 | PASS 279 | SLOW 394 | uncheck Move Planes | page clock |
| 3d.util.option-rotate | 300 | SLOW 369 | SLOW 368 | uncheck Rotate | page clock |
| 3d.util.option-scale-axes | 300 | SLOW 325 | SLOW 419 | uncheck Scale Axes | page clock |
| 3d.util.option-uniform-scale | 300 | SLOW 371 | SLOW 545 | uncheck Uniform Scale | page clock |
| 3d.win.close | 500 | SLOW 646 | PASS 227 | close Results | page clock |
| 3d.win.reset-panels | 500 | SLOW 1224 | PASS 124 | reset panels | page clock |
| 2d.res.phase | 500 | SLOW 839 | SLOW 933 | Phase first key step | page clock |
| 2d.res.play-pause | 500 | SLOW 845 | SLOW 757 | Play | page clock |
| 2d.res.space-toggle | 500 | SLOW 2531 | SLOW 765 | Space | page clock |
| 2d.res.speed | 500 | SLOW 1425 | PASS 56 | Speed first key step | page clock |
| 2d.res.step-back | 500 | SLOW 590 | SLOW 504 | Step - | page clock |
| 2d.res.step-forward | 500 | SLOW 969 | SLOW 735 | Step + | page clock |
| 3d.res.phase | 500 | SLOW 1910 | SLOW 852 | Phase first key step | page clock |
| 3d.res.play-pause | 500 | SLOW 1524 | SLOW 832 | Play | page clock |
| 3d.res.readouts | 500 | SLOW 854 | SLOW 586 | Play | page clock |
| 3d.res.space-toggle | 500 | SLOW 1028 | PASS 135 | Space | page clock |
| 3d.res.speed | 500 | SLOW 2026 | PASS 28 | Speed first key step | page clock |
| 3d.res.step-back | 500 | SLOW 592 | PASS 464 | Step - | page clock |
| 3d.res.step-forward | 500 | SLOW 1194 | SLOW 987 | Step + | page clock |
| 2d.sel.click-replace | 300 | SLOW 577 | PASS 294 | pick | page clock |
| 2d.sel.ctrl-subtractive | 300 | SLOW 656 | PASS 294 | ctrl+click B | page clock |
| 2d.sel.empty-click | 300 | SLOW 1916 | SLOW 462 | click empty canvas | page clock |
| 2d.sel.lasso | 300 | SLOW 1580 | SLOW 552 | lasso release | page clock |
| 2d.sel.marquee | 300 | SLOW 1206 | SLOW 439 | marquee release | page clock |
| 2d.sel.marquee-tiny | 300 | SLOW 1466 | SLOW 770 | tiny marquee release | page clock |
| 2d.sel.mode-additive | 300 | SLOW 1160 | SLOW 372 | click B | page clock |
| 2d.sel.mode-invertive | 300 | SLOW 1151 | SLOW 396 | click B | page clock |
| 2d.sel.mode-selective | 300 | SLOW 591 | PASS 283 | pick | page clock |
| 2d.sel.mode-subtractive | 300 | SLOW 1146 | SLOW 346 | click B | page clock |
| 2d.sel.shift-additive | 300 | SLOW 665 | SLOW 335 | shift+click B | page clock |
| 2d.sel.shift-ctrl-invertive | 300 | SLOW 1271 | SLOW 317 | toggle B off | page clock |
| 2d.util.direct-click | 300 | SLOW 641 | SLOW 377 | pick | page clock |
| 2d.util.hover-highlight | 300 | SLOW 492 | PASS 45 | hover entity | page clock |
| 3d.sel.click-replace | 300 | SLOW 473 | SLOW 356 | pick | page clock |
| 3d.sel.ctrl-subtractive | 300 | SLOW 1164 | SLOW 525 | ctrl+click B | page clock |
| 3d.sel.empty-click | 300 | SLOW 492 | SLOW 419 | click empty canvas | page clock |
| 3d.sel.marquee | 300 | SLOW 770 | SLOW 659 | marquee release | page clock |
| 3d.sel.marquee-tiny | 300 | SLOW 964 | SLOW 541 | tiny marquee release | page clock |
| 3d.sel.shift-additive | 300 | SLOW 736 | SLOW 319 | shift+click B | page clock |
| 3d.sel.shift-ctrl-invertive | 300 | SLOW 838 | SLOW 568 | toggle B off | page clock |
| 2d.shell.inspection-panel | 300 | SLOW 971 | SLOW 389 | tree row select | page clock |
| 2d.tree.select-combination | 300 | SLOW 1070 | SLOW 678 | tree row select | page clock |
| 2d.tree.select-element | 300 | SLOW 550 | SLOW 366 | tree row select | page clock |
| 2d.tree.select-loadCase | 300 | SLOW 1198 | SLOW 780 | tree row select | page clock |
| 2d.tree.select-loadNodal | 300 | SLOW 1009 | SLOW 643 | tree row select | page clock |
| 2d.tree.select-material | 300 | SLOW 972 | SLOW 509 | tree row select | page clock |
| 2d.tree.select-node | 300 | SLOW 937 | SLOW 578 | tree row select | page clock |
| 2d.tree.select-region | 300 | SLOW 524 | SLOW 312 | tree row select | page clock |
| 2d.tree.select-section | 300 | SLOW 862 | SLOW 517 | tree row select | page clock |
| 2d.tree.select-support | 300 | SLOW 708 | SLOW 361 | tree row select | page clock |
| 3d.shell.inspection-panel | 300 | SLOW 1181 | SLOW 630 | tree row select | page clock |
| 3d.tree.select-combination | 300 | SLOW 1662 | SLOW 759 | tree row select | page clock |
| 3d.tree.select-element | 300 | SLOW 949 | SLOW 498 | tree row select | page clock |
| 3d.tree.select-loadCase | 300 | SLOW 1673 | SLOW 840 | tree row select | page clock |
| 3d.tree.select-loadNodal | 300 | SLOW 1435 | SLOW 629 | tree row select | page clock |
| 3d.tree.select-material | 300 | SLOW 1488 | SLOW 690 | tree row select | page clock |
| 3d.tree.select-node | 300 | SLOW 1445 | SLOW 799 | tree row select | page clock |
| 3d.tree.select-section | 300 | SLOW 1320 | SLOW 674 | tree row select | page clock |
| 3d.tree.select-solid | 300 | SLOW 991 | SLOW 535 | tree row select | page clock |
| 3d.tree.select-support | 300 | SLOW 1152 | SLOW 699 | tree row select | page clock |

Totals before {"PASS":301,"SLOW":92,"SKIP":2}; after {"PASS":326,"SLOW":53,"FAIL":6,"SKIP":2}.

READY (TS live)
