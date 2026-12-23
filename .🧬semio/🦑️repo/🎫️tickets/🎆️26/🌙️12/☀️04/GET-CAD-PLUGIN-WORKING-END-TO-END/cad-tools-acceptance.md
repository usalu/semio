# CAD tools: driving guide and browser acceptance run

Script: `cad-tools-acceptance.mjs`. State of 2026-12-22 evening (redesigned tools). Line numbers are from a shared worktree and drift. Nothing has been run in a browser.

## Run

```
node "<ticket>/cad-tools-acceptance.mjs" --origin http://<host>:<port> --smoke
node "<ticket>/cad-tools-acceptance.mjs" --origin http://<host>:<port>
node "<ticket>/cad-tools-acceptance.mjs" --dry-run
```

| option | meaning | default |
|---|---|---|
| `--smoke` | load, page control check, wall, door, box, undo in English; stops itself after 118 s | |
| `--origin <url>` | booted playground (or `SEMIO_PROBE_URL`); a bare origin gets `/?plugin=cad&role=editor&example=default` | required |
| `--only <id>` | tools and runs of one tool (full id or suffix); repeatable | all |
| `--locales en,de` | tool pass and runs per locale; speed uses the first | `en,de` |
| `--phases tools,runs,speed` | parts to run | all |
| `--moves N`, `--latency-budget ms`, `--frame-budget ms`, `--fail-above ms` | speed measurement | 60, 33, 17, 100 |
| `--headed`, `--channel chrome` | visible browser, browser channel; installed Chrome is used when the Playwright build is missing (it is on g1-m16) | |

Output in `🗑️generated/cad-tools-acceptance/`: `result.md`, `result.json` (rewritten after every row), screenshots. Exit 1 on any "failed", "too slow" or "not run".

## How a user drives a tool

`ED` = `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`, `UI` = `🧰️framework/🔨️modules/🖱️ui`, `H` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost`.

### Panes and tools

- Quad layout `ED/🎭️modes/✏️edit/🦀️.rs:80`; panes `shape`, `building`, `energy`, `structure-classic`.
- All 63 tools are reachable: `presentedBy` in `modelDefinition.json` puts concrete into building and FEM into structure. Shape 38, building 13, energy 5, structure 7.
- Start: type the tool key in the action line, Enter. An exact key wins (`ED/⚙️engine/🕹️interaction/⌨️line/🦀️.rs:25`, `ED/🧰️kit/🦀️.rs:997`). Keys are unique per pane.

### Keys in a tool

- Decision table `UI/🔨️modules/⌨️engagement-keys/🟦️.ts`, routed by the window (`UI/🧱️elements/🪟️Window/🟦️.tsx:308`, surfaces `UI/🧱️elements/🔍️WindowSearch/🟦️.tsx:296`).
- Bound keys act at once; `f`/Enter, `u`/Backspace, `x`/Escape (`⌨️line/🦀️.rs:35`); Tab only in the viewport.
- A digit, minus, point or comma starts a value; Enter submits it to the state's numeric field. Another field is typed as `set.<field> <n>`.
- The status row `cad-keys` lists "key label" pairs joined by " · " (`edit/🦀️.rs:517`).

### Pointer and picking

- In a session a left press sends `worldPointerDown`, moves send `worldPointerMove` with a preview revision (`H/👆️pointer-and-drop/🔶️active-utility/🟦️.ts:79-99`); Alt+drag orbits (`:138`).
- Height and distance states publish a `pointer-axis`; the point is the one on that axis closest to the mouse ray. Seen along the axis, the value has to be typed.
- While a state collects operands the scene carries `toolPick` (`edit/🦀️.rs:264`); a click sends `worldToolPick` (`H/🎯️tool-pick/🪝️use-tool-pick/🟦️.tsx:58`), leaves the selection alone, and a refusal shows in `[data-slot="tool-pick-refusal"]` (`H/🟦️.tsx:240`).

### Where things show

| what | DOM |
|---|---|
| session active | `[data-slot="engagement"][data-session-active="true"]` |
| prompt | `[data-slot="engagement-step-heading"]`, "Step: …"/"Schritt: …" |
| keys, readouts, typed values | `[data-slot="engagement-status-item"]` (`cad-keys`, `cad-readout-*`, `cad-value-*`) |
| dimensions | `[data-slot="world-annotation-list"] li` |
| scene | `[data-surface-id]` with `data-instances-json`, `data-meshes-json`, `data-engagement-preview-json`, `data-viewport-camera-json` (`H/🟦️.tsx:154-168`); it is also `[data-engagement-viewport]` |

Undo is `mod+z`; readiness is `document.documentElement.dataset.semioOsReady`.

## Page control comes first

Every locale session, smoke or full, first checks the harness itself (`<locale>-control.png` on failure):
1. A middle click in the building viewport makes its window active and leaves no text field focused.
2. `data-viewport-camera-json` holds finite position and target, a positive zoom and a viewport wider than 100 px.
3. Key `w` starts the wall tool and its heading is readable.
4. The pointer is moved next to three whole-metre ground points. The editor's own snap marker (`[data-slot="world-annotation-geometry"] g[data-annotation-id$="-snap"]`) must appear within 4 px of where the harness projects the point, in at least two of the three.
5. Escape leaves and the document is unchanged.

If one fails, the run stops with "page control is wrong", the observed values, and everything else "not run". Nothing is then said about the editor.

## Causes

Each failed, slow or unrun row names a cause and its evidence (expected, shown, screenshot):

| cause | meaning | examples |
|---|---|---|
| `editor` | the app showed something else than specified, read through a verified channel | console or request error, wrong prompt or key row that was read, Escape or undo not working, bounding box differing from the simulator, slow display |
| `script` | the harness could not drive or read it | point off screen, orbit failed, TypeError in the script, simulator failure, control check on focus or camera |
| `unclear` | either is possible | Playwright timeout on a selector, nothing readable, runs that pick faces or vertices or orbit, hand-derived expected boxes, no display update at all, control check on the marker |

## What the run proves

1. **Load**: all four panes, locale applied, no console error or failed request (`<locale>-load.png`).
2. **Tools** (63 from the asset folder, each locale): starts by key, prompt, every labelled key in the key row, live values follow the pointer where the asset declares them in the first state, leaves with Escape, nothing changed.
3. **Runs** (42): the 18 required ones (wall chain closed, door, window, slab, roof, stair, column grid, box, cylinder, curve, loft, extrude with height drag, fillet, union, split with a face, face area, vertex distance, FEM line) and 24 more. 26 replay the owners' files in `interaction-scripts`. Each run creates its scene objects through the UI, checks prompts and live values on the way, compares bounding box and part count with `simulate-interaction.py` (grid 1 m), and undoes in exactly as many steps as there were commits.
4. **German and English**: phases 2 and 3 run in both.
5. **Speed**: wall, railing, window next to 40 openings (a 60 m wall built through the UI) and move; pointer move to updated preview, readout or dimension, and frame time, p50/p95/max; on the example and with four 16 x 16 column grids (a grid is capped at 256, so 1,024 objects). "passed": p95 update at most 33 ms and p95 frame at most 17 ms; "too slow": up to 100 ms; "failed": above, or the display does not update.

The update time is split, each part with p50/p95/max: input handling (pointer event to the first message to a worker), plugin (inside the worker, message in to answer out), transfer and waiting (the rest of the round trip), rendering (last answer to the next frame). It is observed by wrapping `Worker.prototype.postMessage` in the page and `postMessage` inside each worker; where the runtime uses other channels, or kept its own reference to `postMessage`, the part reads "not observable". The first post after the pointer event may be an unrelated message, so read the split as an estimate. Times include up to one frame of quantisation, and a p95 frame time close to 17 ms can exceed it by timer jitter alone.

Commands are sent the way a user sends them: the key wherever one exists (Enter for `confirm`, also on the loft options step), a bare number wherever it reaches the field. Where a `set.*` value has a key but a bare number goes elsewhere (line angle `n`, sphere diameter `d`), the script presses the key and then types the number, as the key row invites; the current engine does not seem to arm the value, so expect these two runs to fail until it does. `set.*` values with no key at all are typed by event name, which only a user who knows the internal id could do; each is recorded under findings and listed by the dry run (`typedByName`). The dry run fails if an event is typed by name although a key does the same.

`--smoke` covers page control, 1, and the wall, door, box and undo.

## Dry run (2026-12-22)

No problems: 63 tools, all presented, unique keys, en/de labels and prompts; all 42 runs, the 3 smoke runs, their scene objects and the speed scene commit in the simulator; all 18 required runs exist; the used selectors are still in the sources. It does not execute any browser code, so syntax and simulator plans are checked but the DOM driving is not.

## Assumptions not verified in a browser

1. Surface ids are `window:cad-play-<pane>` or `cad.play.scene3d/<pane>`; the selectors read from source match the rendered DOM.
2. `ui.chrome.locale` in localStorage switches the language; boot fails if the placeholder disagrees.
3. World to screen with `three` from the camera JSON (z up; orthographic frustum equal to the element size).
4. A middle click focuses the viewport without picking (needed for keys and Tab); Alt+drag orbits.
5. Pick points: top face of solids, middle of the first curve segment, the given corner or face centre; faces and vertices of solids need the uncompiled tool-pick edits.
6. Meshes expose `positions` and `edgePositions`; the bounding box of new or changed objects equals the committed geometry. Fixed expectations exist where the commit is a `command.finish` without geometry (cylinder, circle, arc, plane, sphere, loft, extrude, fillet, chamfer, booleans, split). Those are hand-derived, not simulator output. The interpolated curve has 0.6 m tolerance.
7. Scene objects are built with tool defaults where the simulator's scene does not say otherwise (wall thickness 0.2, height 2.7).
8. Pressing the key of a `set.*` value arms the next typed number (line angle, sphere diameter).
9. The measured value appears in the heading, a status row or an annotation.
10. Every store change of one commit is one undo step; a run that fails is undone until the scene matches again.
11. Speed assumes each pointer move changes preview, readout or dimension.
12. The snap marker is drawn for a free grid point in the first wall state, and grid snapping is 1 m.
