# shell-release 08 to 10: editor host patches

Judged tree `f58975f9e9af`, applied after 01..07. Nothing has been seen rendered and nothing was type-checked (no build ran).

## 1. Frame all / frame selection (`08-view-fit.patch`)

Already there: 3D preview buttons (in the top-right rail, when the scene has `fitJson` and instances), 2D preview buttons (when the scene has `framing`), Shift+1/Shift+2 in both, tooltips with the shortcut.

Changed:
- Node graph: the same two buttons, top right (flow engine only, graph not empty). The WASM graph surface has no fit intent, so it gets none.
- Node graph keys: Shift+1/Shift+2 by physical key (on a Swiss layout Shift+1 types `+`, which used to zoom). `0`/Shift+0 still work.
- 2D preview: buttons moved above the bottom window chips; language from the shell preference instead of `documentElement.lang`.
- Enter and Space on the buttons no longer reach the surrounding graph or canvas key handlers.

Open: on 3D desktop the tool runs panel can cover the 3D buttons (see `trial-findings.md`).

## 2. Rename (`09-rename-node.patch`)

F2, the node list's Rename entry and double click now rename **variables** as well as clusters, through `renameCluster` (procedural graph authoring writes `name` for both). Clusters keep double click = open.
The flow plugin's editor refuses `renameCluster` on anything but a cluster; it is not part of this site.

Blocked on Rust:
- Operator, note, image and output nodes have no name field, and there is no command to rename them.
- Slider `label`: the 2D inspector already edits it. 3D has no command (`patchFlowWidgets` takes `value` only, `change-widget-input` refuses sliders).

## 3. Slider min, max, step, precision (no patch)

- 2D: the inspector form already edits label, value, min, max and step (`nodeGraphEdit` / `setNodeParam`).
- 3D, blocked on Rust: `patch_leaves` in generation3d `patch-flow-widgets` accepts only `field == "value"`; `change-widget-input` answers `UnknownChannel` for `InputSlider`; no mutation changes a slider's range. Needed: `patchFlowWidgets` accepting `min`, `max`, `step` (an `update-widget` leaf) and inspector rows for them (today the range is read-only text).
- Precision, blocked on Rust for 2D and 3D: `Widget::InputSlider` has no precision field.

## 4. World3dHost (`10-world3d-parity.patch`)

Ported: `useSurfaceNameV1`; language from the shell preference (no `"en"` fallback); `shadows="percentage"`.
Not ported (each needs modules the judged tree lacks): lighting rig, render quality and dpr, ambient occlusion, tone mapping constant, keyboard nudge, held input, stable layer handlers.
The judged host already passes an alpha `gl` for transparent backgrounds.
Note: the live repository tree's `World3dHost` has no `ViewFitControlV1` and no `requestRef` for `WorldViewFit`; the next captured tree may lose the 3D buttons.

## Tests

`node shell-release-test.ts` (Node 24; there is no `bun` on this machine, the script no longer uses Bun-only API): passed, 24 patched files parse, failure store and status cases as before, 14 layout rules (9 new), 10 key cases, 6 rename cases plus 3 invalid inputs, 2 rendered states of the fit buttons (en, de) with `react-dom/server`.

Not tested: rendering, placement, focus and pointer behaviour, double click, the World3dHost changes beyond parsing and text rules. The existing vitest suites of the judged tree were not run against the patched files. The key and rename cases have no third-party comparison.
