# 🖌️ Painting comfort and discoverability (2026-12-22)

## Failures and limits
- **Nothing was run, compiled or typechecked.** All tests are "written, not run"; all Rust is unverified. Two early fleet runs were refused ("observation exceeded 8000 ms", "no-cut", blocker g1-m10-682); local runs are on hold.
- The first delivery was broken on the canvas, fixed in the follow-up: the React hit test never matched drawing paths, and the canvas published no `selectionIds`, so a right-click could not tell a selected layer from another.
- Rows with arguments borrowed another binding's shortcut; fixed in React and wgpu.
- `Cargo.lock`: the root lock has no entry for the tool crate. The `semio-s-artifact-draw-drawing-style` line was added by hand to the five untracked locks that have one (draw artifact, hub, layout artifact, layout bridge, fixture-sweep). Check at the first compile.
- React: assumes the `interactionSelect` promise settles after the selection is applied.

### wgpu: what its building blocks do not allow, or what is not done
- The recent row in the colour popup has no EN/DE heading (popup cells carry no group label).
- Only swatch picks are remembered; typed hex or channel values are not (React remembers every commit).
- A document swatch is drawn as the colour input's chip with its hex text, not a bare chip.
- The menu has no canvas view rows (fit selection and so on) that React adds.
- No test for the `commit="swatch"` to swatch-input mapping (crate-private function).
- Crate source-size limits for the two added files were not checked.

## Follow-up (same day)
- Right-click on an unselected layer (canvas or layer row) selects it first; inside a multi-selection keeps it (React and wgpu). Keyboard-opened canvas menus point at no layer.
- wgpu: canvas hit test, layer-row menu (Draw accepts the shell's `window` surface with a `tree` hit), real one-click swatches, a persisted recent row in the colour popup with arrow-key access, argument-aware shortcuts.

## What a user can now do
- Drag gradient handles on the canvas: linear start/end, radial centre/radius, move stops, drag the line to add a stop, drag a stop away to remove it. One undo step per drag.
- Pick document colours in the properties panel and recent colours under every colour input (stored locally).
- Right-click the canvas or a layer row (or Shift+F10 / menu key) for the commands valid for that target.
- Paste in place with Ctrl/⌘+Shift+V or from the menu. Copy, cut, paste keep the framework shortcuts (checked by reading code only).

## Files
Draw, under `✳️any`:
- `🧬️schema/🧮️geometry/🎛️handles/🌈️gradient/` (Rust, TS, tests) and fixture `🧪️tests/🧫️fixtures/🧮️geometry/🌈️gradient-handles/`
- `🧬️schema/🎨️fill/🖍️swatches/` and fixture `🧪️tests/🧫️fixtures/🎨️fill/🖍️swatches/`
- `✏️editor/🖱️context-menu/🦀️.rs`, `🖥️play-app`, `🦀️.rs`, `🛂️manifest`, `🗣️terminology`
- `✏️editor/📌️panels/🔍️properties/` and `🎬️actions/` (menu groups, fixture, Rust/TS tests)
- canvas-pointer-down (tool context, canvas tool, drawing session, pointer trace job, Cargo.toml) and the canvas window
- `🧪️tests/🔬️unit/🧰️utility-laws` (paste-in-place binding)

Framework (renderer elements and UI):
- `🗣️Interpreter/🎨️swatches/`, `✍️input-views`, `🖱️tree-menu/`, `🧱️node-tree`, `🖱️surface-menu`
- `📐️Canvas2dHost/🟠️context-menu` and host
- UI I18n keys and EN/DE content

wgpu: `🎞️Scenes/…/🖌️canvas2d/🎯️context-target/` (new, with tests), `🎨️scene-render-entry`, `📐️Canvas2dHost/🎨️paint` (path hit), `🗣️Interpreter/…/🧊️wgpu` (scene and tree-row lookup), `🐚️Shell/…/🧊️wgpu` (menu, shortcuts, recent-colour storage), UI `colour-picker-model`, `picker-cells`, widget keyboard and `widget-nodes`.

## To run
Gradient, swatches (schema and Interpreter) and context-menu TS tests; Rust tests of the geometry, model, editor-interaction and editor crates; renderer typecheck; follow-up: `picker-models` (UI), scene-canvas2d context-target tests, shell shortcuts test, surface-menu and Canvas2dHost path-hit TS tests.
