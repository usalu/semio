# 🖊️ Pen tool, canvas navigation and skew

## Round 3 (22.12): arcs, touch and pen, focus loss

### Failures and gaps first
- Nothing of this round was compiled or run (test hold). Every test below is **written, not run**.
- Not done: larger handle hit areas for touch. Handles are hit-tested in the draw plugin and the pointer contract carries no pointer type.
- Not done: long press on a wgpu 2d canvas (React has it).
- wgpu palm rejection only knows a pen that was already down with pressure: a touch beside it is ignored, and a pen landing beside fingers takes over. There is no grace time after the pen lifts (React has 400 ms).
- Native winit: wheel and trackpad deltas are now negated to the DOM sign the shell expects, and `PinchGesture` is forwarded. From the winit documentation, not tried on a machine.
- A click-built pen draft survives a window switch on purpose; only the running press, pan or held Space ends.
- wgpu hover now sends `canvasPointerMove` without a press; an older wgpu test that expects no action on a bare move would fail.
- Range-edit check: the only cut of foreign code was the reported one in `🎯️tool-context` (`path_layer`, `sketch_preview_segments`, restored by the reviewer). No other unintended removal found in the files I edited.

### Done
- Pen hover and press work on arcs (exact split), on the closing edge (a line is inserted before `close`) and on every selected path: `PenIndex` (Rust and TS) indexes 4,096 segments per pointer move, 262,144 at most.
- Draw publishes meta `gesture` while a pen path is being drafted.
- wgpu: hover moves; two fingers pan and pinch and cancel the first finger's gesture; trackpad scroll pans and pinch zooms; window blur cancels every canvas gesture and held Space.
- React: blur or a hidden page cancels the running press or pan; `PalmGuard` ignores touches beside or just after a pen.

### Tests (written, not run)
- `🧮️geometry/🖊️pen` fixture and both twins; `🔬️canvas-tool/🦀️.rs` (42 selected paths).
- `🔬️wgpu-canvas2d/🦀️.rs` (hover, two fingers, blur, wheel); `📐️Canvas2dHost/🧪️tests/🎡️wheel-intent.test.ts`.
- `👆️gesture/🧪️tests/🔬️unit/✋️palm-guard.test.ts`; `🎨️react-renderer/🧪️tests/gesture-abort.test.tsx`. Check that the vitest configs include these new files.

## Failures first

- wgpu space-pan did not work before this round: the Space key never reached the handler that recorded it (`handle_key` consumes Space itself). Fixed in `handle_key`; the test for it is written, not run.
- The pen TS test imported `paper`, which is not declared or installed. It now uses `three`.

## Not verified / open

- **Nothing was compiled or run. All code and tests below are "written, not run".**
  - `repo cargo` refuses with `stale-binary-contract` (blocker `g1-m10-675`).
  - The pen geometry TS test run ended with exit 75 (tool snapshot not ready); later local runs were stopped under the test hold.
  - `repo fleet run test-file` (pen and handles TS tests) refused with `no-cut`.
- Skew has no relative `skew-layers` mutation: the release writes one absolute `update-layer-transform` per addressed layer (one transaction, one undo step). Concurrent edits to those transforms are overwritten on replay instead of composed. Long-term fix: a `skew-layers` leaf mirroring `scale-layers`.
- Pen hover editing: arcs offer only their anchors; the edge a `close` segment draws implicitly cannot be split; only the first 16 selected paths are looked at.
- `selectDirect`: a `ctrl`/`cmd` press on an unselected spot still adds to the selection instead of dragging (existing behaviour); snapping suspension applies once a drag is under way.
- The feature matrix was not updated (no evidence yet).

## What a user can do (once it compiles)

- Pen: click places a corner; press-drag pulls symmetric cubic handles; `alt` breaks the pair; `shift` constrains to 45°; clicking the first anchor closes; `enter` or double-click finishes open; `escape` cancels; `backspace` removes the last anchor (without a draft it deletes the selection as before); rubber band, anchors and handles are previewed.
- Starting on an endpoint of a selected, visible, unlocked open path continues it; ending on its other end closes it.
- Pen on a selected path (no draft open): a click on a segment adds an anchor, a click on an inner anchor removes it, `alt`-click converts corner/smooth. The ends of an open path keep continuing it. One undo step each.
- Markers: a square on the closing anchor of a draft, a plus, a cross or a diamond for add, remove and convert.
- `ctrl`/`cmd` in a drag: snapping is off. On a side handle the drag also skews; nowhere else does it change the result.
- Skew: with `selectDirect`, drag a side handle while holding `ctrl`/`cmd` (also when held at the press). `shift` steps 15°, `alt` shears about the centre line.
- Navigation: React already had space-drag, middle-button pan and pointer-anchored wheel/pinch zoom without a tool change, camera kept per window. The wgpu renderer gained space-drag pan.

## Files

`D = ✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing`, `S = D/🏅️standards/🔖️1/🪆️subsets/✳️any`, `C = D/✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down`.

- Pen geometry (Rust + TS twin, three.js oracle): `S/🧬️schema/🧮️geometry/🖊️pen/`, fixture `S/🧪️tests/🧫️fixtures/🧮️geometry/🖊️pen/🔣️.json`.
- Pen tool: `C/🖊️pen-draft/🦀️.rs` (new), `C/🛠️canvas-tool`, `C/🎯️tool-context`, `C/🖌️drawing-session`, `C/🦀️.rs`, canvas window render.
- Backspace command `canvasDraftBackspace`: `S/✏️editor/🎮️commands/🔙️canvas-draft-backspace/` (new), editor dispatch, manifest (EN/DE, keybinding), gesture owners, proof catalog, command laws, prelude.
- Skew: `S/🧬️schema/🧮️geometry/🎛️handles/` (`skew_motion`/`skewMatrix`, `transform_motion`), fixture `S/🧪️tests/🧫️fixtures/🧮️geometry/📐️skew/🔣️.json`, canvas tool, tool context, session, gesture owners (a `mod` press on `selectDirect` now runs the grab preparation and grabs only a handle).
- wgpu space-pan (under the os renderer engine): scene-state (`set_canvas_space_held`), scene input, interpreter pan utility, frame-actions `handle_key`, shell blur drain; test `space_held_primary_drag_pans_instead_of_editing` in the shell `wgpu-shell-input` tests.
- Tests: `S/✏️editor/🧪️tests/🔬️canvas-tool/🦀️.rs` (pen curve/close, backspace/escape, continuation, skew, hover add/remove/convert, close marker, modifier cases).

## Checks

| Check | Result |
| --- | --- |
| Rust build and tests | not run |
| `🖊️pen` TS test | not run (exit 75, then fleet `no-cut`) |
| `🎛️handles` TS test (incl. skew cases) | not run |
| pen target/edit fixture (Rust + TS) | written, not run |
| wgpu space-pan test | written, not run |
