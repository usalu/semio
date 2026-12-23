# Raster browser checks (2026-12-22)

Written before the app was up. **No check has run against the app.**

## Run

```sh
cd "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END"
BUN="$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun"
APP="http://localhost:6060/?plugin=raster&example=demo"
"$BUN" 🔬️raster-checks.ts "$APP" all          # everything
"$BUN" 🔬️raster-checks.ts --list               # names
"$BUN" 🔬️raster-check-selftest.ts              # helpers against their own page, no app
```

Several names may be given at once. `RASTER_BROWSER_HEADED=1` shows the browser (the clipboard checks then use the real system clipboard).

| Area | What | Command |
| --- | --- | --- |
| 1 | every raster window renders with content | `"$BUN" 🔬️raster-checks.ts "$APP" windows` |
| 1 | every example loads and can be switched to and back | `"$BUN" 🔬️raster-checks.ts "$APP" examples` |
| 2 | JPEG import equals the sharp decode (max 6, mean 1 per channel) | `"$BUN" 🔬️raster-checks.ts "$APP" import-jpeg` |
| 2 | a rotated JPEG arrives upright | `"$BUN" 🔬️raster-checks.ts "$APP" import-jpeg-orientation` |
| 2 | GIF import shows exactly the first frame | `"$BUN" 🔬️raster-checks.ts "$APP" import-gif` |
| 2 | PNG export equals the sharp composite (max 1) | `"$BUN" 🔬️raster-checks.ts "$APP" export-png` |
| 2 | JPEG export equals the sharp composite on white (quality 90: mean 2, max 40) | `"$BUN" 🔬️raster-checks.ts "$APP" export-jpeg` |
| 2 | JPEG quality and background colour are applied (quality 60: mean 4, max 70) | `"$BUN" 🔬️raster-checks.ts "$APP" export-jpeg-options` |
| 3 | copy, cut and paste of a layer inside the app | `"$BUN" 🔬️raster-checks.ts "$APP" clipboard-layer` |
| 3 | an image pasted from the system clipboard becomes a layer | `"$BUN" 🔬️raster-checks.ts "$APP" clipboard-system-image` |
| 4 | dragging a row reorders the stack, with undo and redo | `"$BUN" 🔬️raster-checks.ts "$APP" layers-drag-reorder` |
| 4 | two layers can be selected together and acted on | `"$BUN" 🔬️raster-checks.ts "$APP" layers-multi-select` |
| 4 | group and ungroup keep the picture, with undo and redo | `"$BUN" 🔬️raster-checks.ts "$APP" layers-group-ungroup` |
| 4 | a layer goes into a group by dropping on its row and by the Move into row | `"$BUN" 🔬️raster-checks.ts "$APP" layers-drop-into-group` |
| 4 | move up and move down change the picture, with undo and redo | `"$BUN" 🔬️raster-checks.ts "$APP" layers-move` |
| 4 | merging the selection keeps the picture, with undo and redo | `"$BUN" 🔬️raster-checks.ts "$APP" layers-merge` |
| 5 | colour range, grow, shrink, radius, invert and feather | `"$BUN" 🔬️raster-checks.ts "$APP" selection-refinement` |
| 5 | all 16 blend modes against librsvg feBlend (max 2; dodge and burn 5) | `"$BUN" 🔬️raster-checks.ts "$APP" blend-modes` |
| 5 | crop to selection and crop by numbers, with undo and redo | `"$BUN" 🔬️raster-checks.ts "$APP" crop` |
| 6 | a long stroke and 100 strokes survive save, reload and reopen | `"$BUN" 🔬️raster-checks.ts "$APP" stroke-persistence` |
| 7 | main commands by keyboard, English | `"$BUN" 🔬️raster-checks.ts "$APP" keyboard-en` |
| 7 | main commands by keyboard, German | `"$BUN" 🔬️raster-checks.ts "$APP" keyboard-de` |
| 8 | speed on a 1000x1000 document | `"$BUN" 🔬️raster-checks.ts "$APP" speed-1000` |
| 8 | speed on a 4000x4000 document | `"$BUN" 🔬️raster-checks.ts "$APP" speed-4000` |
| 9 | cancelling a running import leaves the document unchanged | `"$BUN" 🔬️raster-checks.ts "$APP" cancel-import` |
| 9 | cancelling a running archive export leaves the document unchanged | `"$BUN" 🔬️raster-checks.ts "$APP" cancel-archive-export` |

## Results

- `pass`, `fail`, `not checked` (the reason says what could not be observed), `measured` (speed). A check that records no observation is `not checked`.
- Each check has its own browser and storage. Exit code 1 on any `fail` or `not checked`.
- Per check: `🗑️generated/raster-checks/<name>/result.json` with console errors, page errors and failed requests; `failure-N.png` on `fail` and `not checked`. An uncaught page error fails the check.
- A failed step inside `keyboard-*`, `selection-refinement`, `blend-modes`, `windows` and `clipboard-layer` does not stop the others; all are listed in the reason.

## Oracles and tolerances

- PNG, GIF, crop, grow, shrink: `sharp`, exact or max 1.
- JPEG import: max 6, mean 1. JPEG export: q90 mean 2, max 40; q60 mean 4, max 70, against the flattened source. These bounds are estimates; the measured difference is printed as a note.
- Blend modes: librsvg `feBlend` through `sharp`, max 2, dodge and burn 5. Feather: `sharp.blur`, max 8, mean 1.
- Speed: pointer move and undo key to the first composited screencast frame showing the change; frame intervals are quantized to the display frame. Import and export times include the menu clicks.

## Files

- `🔬️raster-checks.ts` checks, `🔬️raster-check-app.ts` editor operations, `🔬️raster-check-harness.ts` pixels, clipboard, timing, runner, `🔬️raster-check-selftest.ts`.
- `🔬️raster-check-driver.ts`: `boot`, `action`, `png`, `stroke`, `verifyExampleWindows` and the selectors, moved out of `🔬️raster-browser-workflow.ts`, which now imports them (its options are unchanged). `🔬️raster-archive-workflow.ts` imports only the parts that were identical.

## Proven without the app

- Type check of all six scripts (framework packages stubbed): two errors, both in `🔬️raster-browser-workflow.ts` lines 355 and 366 (`waitForFunction` with an element handle), code that was not changed.
- Self-test 9/9: canvas pixels equal `sharp` and one level off is caught; clipboard image write, read and paste by key press; copy and cut events; a 150 ms delayed paint measures 155 to 170 ms and no paint gives no number; 60 ms frames and long tasks are seen; file chooser, download, waits; runner outcomes, timeout, screenshots, console and request collection.
- With an unreachable address all 26 checks report `fail`, none passes.
- Not proven: every selector and every expectation about the raster app. The old workflows were not run after the move.

## Assumptions to check on the first run

- Inspection rows and inputs have DOM ids ending in `raster-inspector.<key>` and `.input`; tree rows end in `/<layerId>`.
- Ctrl/Cmd or Shift click adds a tree row to the selection. Drag uses HTML5 drag and drop.
- The export is as large as the bounding box of the visible layers.
- The command palette (`mod+p`) lists the app commands; `os.openTaskManager` opens the task list.

## Hooks that are missing

Nothing was found that cannot be driven. Two things are observed indirectly:

- The pixel selection has no readable state; checks compare the content of the `aria-hidden` overlay canvases, `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🟦️.tsx:434-435`.
- Layer rows carry no layer-id attribute; they are matched by DOM id suffix (`…/🗣️Interpreter/🪪️stable-dom-ids/🟦️.ts:24`).

## Expected to fail

- Anything whose Rust has not compiled, or whose plugin descriptor was not regenerated (`clipboard-system-image` needs the new media port).
- `layers-multi-select`: pointer multi-selection in the tree was never confirmed.
- `cancel-import`, `cancel-archive-export`: the task may only cover the file transfer, or end before Cancel is reachable (`fail` or `not checked`).
- `stroke-persistence`: long strokes were never run; `notes-save-and-reopen` lists size limits.
- `keyboard-*`: reaching the canvas and panels by Tab was never tried.
