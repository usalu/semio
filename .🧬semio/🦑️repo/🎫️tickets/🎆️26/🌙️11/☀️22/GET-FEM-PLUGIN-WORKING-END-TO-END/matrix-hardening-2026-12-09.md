# 🔒️ Matrix Hardening (2026-12-09)

Static change, not run (servers down during the wasm build). Everything passes `node --check`; `node run.mjs <app> --list` and `node coverage.mjs` (320 of 320 inventory rows linked) execute. First browser run must be treated as calibration (see "Calibrate on first run").

Files: `matrix-v3/budgets.mjs` (new), `lib.mjs`, `run.mjs`, `report.mjs`, `checks-core.mjs`, `checks-model.mjs`, `checks-results.mjs`, `checks-viewer.mjs`. `exportArchive` in `checks-core.mjs` is kept (only the download-latency measurement was added inside it).

## Latency budgets and SLOW

- `budgets.mjs` holds the area table and `judge()`. A check can override with `interactiveMs` (first observable effect) and `settleBudgetMs` (solve finished).
- `run.mjs` resets `x.effects` per check, takes `max(effects)` (or `res.effectMs`), and emits status `SLOW` (pass false, counts as failure, exit code 1) when a correct check exceeds a budget. Rows carry `interactiveMs`, `effectMs`, `settleMs`, `settleBudgetMs`, `latency` (`measured`, `static`, `unmeasured`). The run ends with a status tally. `--list` now also prints the budget; `report.mjs` has a SLOW column, lists SLOW with FAIL, and shows effect/budget per row.
- Effects are recorded by: `x.timed(action, cond)`, `x.fx(ms)` (image probes, minus one screenshot probe cost), `x.lat(ms)`, `pickAt({lat})`, `selectRow({lat})`, every `runAction` with `verify` (time from execute click to verify), `editField` and image-gesture `drag({fx})` (first image change after the first move).
- Pure-state checks are marked `static: true` (no action to time).

| Area | Budget (ms) | Notes |
|---|---|---|
| shell, selection, utilities, tree, viewer | 300 | panels, picks, hover, utilities |
| camera | 500 | first image change after first drag step |
| windows | 500 | |
| settings | 600 | |
| playback | 500 | |
| language, inspection, delete, history, actions, clipboard, roles, results | 1500 | edits until the document reflects them; results = first caption or image effect |
| import-export | 5000 | download start, import alert |
| examples | 30000 default | explicit per check below |

Explicit overrides: `shell.fullscreen` 800, `theme.dark` 1500, `example.listing` 500, `example.demo` 30000 (settle 120000), `example.concrete-forest` 60000 (180000), `example.house` 90000 (240000), `example.no-example-then-demo` 30000 (120000), `act.setActiveExample` 30000 for 2D and 90000 (settle 240000) for 3D, `io.import-archive` settle 120000, result display checks settle 120000 (mode-index 200000).

## Fixed sleeps

The generic 1.5 s post-action wait in `performVerb` is gone: without `verify` the action returns `unverified` and the caller waits on its own condition (commit, create alternative, copy, export, set selection mode now do; transform actions verify by command count). All fixed waits in `checks-*.mjs` were replaced by `x.until`/`x.stable`/`x.changed`/`x.equals` conditions, except the playback samplers (`frames`, readout sampling), which sample on purpose. In `lib.mjs`: `panel`, `openWorkbench`, `expandGroup`, `openCases`, `selectRow`, `refId`, `util`, `radio`, `options`, `chooseOption`, `setLanguage`, `calibrate`, `boot`, `scrollTree`, `optionsLayout` and `canvasLayout` wait on conditions (`settled`, `layoutSettled`, `treeSettled`, `stable`). Remaining sleeps: poll intervals, 100 ms gesture pacing, the hover floor (`MATRIX_HOVER_MS`, default 400 ms, replaces the old 1.5 s hover), legacy-caption mode.

## Weak checks (audit table)

| Check | Now asserts |
|---|---|
| `viewer.mesh-overlay` | Edge pixels over 200 in 2D and 3D (3D no longer always passes). If a switch/checkbox named mesh, overlay or edge exists (also searched in Settings): toggling it changes the image and toggling back restores the identical hash. |
| `act.setActiveExample` (2D) | 2D now switches to "No example" (0 nodes, combobox reads No example), then back to Demo with identical counts and combobox. 3D: House, combobox and counts change, Demo restored with identical counts. |
| `ckp.create-alternative` | Commits first, then the History alternative list gains exactly one new row; no vcs error. |
| `clip.copy-paste` | Copy leaves the element count unchanged, Paste gives +1 element and exactly one new id; clipboard text is read (sentinel written first) and reported (system or internal clipboard). `clip.cut-paste` also asserts the cut id leaves the tree. |
| `win.focus` | Results tab removed after the click, Model tab and view kept and drawn, Model view over 1.2 times wider; `win.focus-restore` requires it narrower again. |
| `util.pan`, `cam.pan-*` | Structure-pixel centroid shift is collinear with the drag (abs cos above 0.85), 0.3 to 3 times its length, returns within 25 percent after dragging back; the sign is reported. |
| `util.wheel-zoom`, `viewer.wheel-zoom` | Structure spread (rms radius) changes over 5 percent and returns within 15 percent after the reversed wheel. |
| `cam.orbit-*`, `viewer.drag-camera`, `viewer.pan-and-left-orbit` | Horizontal orbit changes 500+ pixels and returns to under 35 percent of that after dragging back; 2D viewer left drag must pan as above. |
| `util.hover-highlight` | Highlight centroid within 80 px of the entity (or tree change) and the image returns to the empty-canvas hash on leave. |
| `focus.*` | See new checks. |
| Edit fields (`lib.mjs editField`, all `edit.*`, `res.resolve-after-edit`, `res.stability`, `io.import-archive`) | After the input box matches, the entity is deselected and re-selected and the field is re-read until it equals the new value, so the document value is asserted. Latency: a cheap document witness where the tree shows it (node X, Y, Z coordinates, names, load value, pressure), else the re-selected read minus a measured no-op reselect baseline. `refuse: true` asserts a refused edit reverts to the old document value (`res.error-caption`). |
| `res.deformation-scale`, `res.modal-count`, `res.buckling-count` | No `doc === null` loophole: the Inspection summary must show 500, 4 and 2. |
| `res.step-back` | Returns to the exact start image hash. |
| `res.phase` | Slider reads 0.5 and the image changed. |
| `ckp.commit` | Checkout Checkpoint row becomes enabled (fresh state), or the History list text changes if it already was enabled. |
| `ckp.switch-alternative` | Target current and former current not current. `ckp.checkout` waits on conditions only. |
| `res.speed` | Value changed and playback at that speed shows at least 2 distinct frames. `res.readouts` frozen means caption unchanged for 1.5 s. |
| `act.clearSelection`, `act.selectAll`, `act.translate/rotate/scaleSelection` | Verified through summary, selection count, command count; transforms compare images with the palette closed. |
| `example.listing` | Also asserts "Demo Session" stays unlisted (U7). |
| `cam.set-camera` | Still SKIP by design (host gesture only). |

## New checks

- Focus Entity, recentring measured: `focus.entity` (node), `focus.element`, `focus.solid` (3D) or `focus.region` (2D), `focus.support`, `focus.load`. The view is displaced by a wheel zoom at the view corner, the entity's highlight position is found by diffing selected against deselected images (selection cleared by the palette action), Focus is clicked, and the highlight must end within 12 percent of the view size from the view centre, having been farther away (or off-screen). A missing Focus button fails (inventory F39 lists it). An undetectable highlight is a SKIP, not a pass. Each reloads afterwards.
- `inspect.select-cap` (3D, slow): loads House, reads the node count (needs over 24), reads node ids by scrolling the tree, opens an element's Start select, asserts the list reaches node #N (U6, 24-option cap), picks the last node and re-reads it from the document.
- `example.listing` Demo Session absence (U7).

## Calibrate on first run

- Image probes cost one screenshot (about 100 ms). `fx` subtracts one probe (`x.imgProbeMs`, measured at boot); DOM probes are not adjusted. Budgets of 300 ms are tight; expect SLOW to show real findings and some probe noise.
- Hover and pick latency depend on `MATRIX_HOVER_MS` (default 400). If picks miss, raise it; the old value was 1500.
- Pan sign, orbit and zoom thresholds (500 px, 5 percent, 15 percent, cos 0.85) and the structure colour rule (`STRUCTURE_RULE`, same as calibration) are untested; viewer apps fall back to image-diff when fewer than 50 structure pixels are found.
- Edits add one reselect probe each (about 2 to 3 s per edit check); `res.stability` is longer.
- Not done: matrix sharding, 8 ms native visual-job flake, the 87 NOT TESTED inventory rows other than the ones listed above.
