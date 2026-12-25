# 🖱️ Nest 2D: pointer input on the sheet canvas

## Cause
`🚀️editor-assembly/🦀️.rs` declared every canvas input with `builder.command(..)`. The React canvas host wires input only for actions of the window:
`Canvas2dHost/📷️camera-owner/🟦️.ts` (`resolveCanvas2dWindowInput`, `allowsCanvas2dCameraSync`) reads `resolveWindowActions`, which ignores commands.
Both real faults: no selection or drag, and no drag from the Parts list (`catalogueDrag` false). Not test artefacts.

## Verified in the browser (old build, port 6048)
- Window input of `nest2d-layout`: `pointerActions: []`, `catalogueDrag: false`, no `onDrop`/`onDragOver` on the surface.
- App definition: `canvas*` are in `commands`, not in `actions`; only `change-camera` is an action.
- Correction: the earlier "guest refuses `canvasPointerDown`" was caused by my own in-memory patch (commands copied into `actions`, so the funnel no longer addressed them as commands). The shell addresses every declared command (`withDeclaredCommandAddressV1`, effect re-entry too), so commands themselves are not refused. Only the canvas host capability reads are the gate.

## Found by reading code
- `canvasPointerUp` was View-kind but emits the drop/turn mutation; `require_operation_emitting_kind` (`📄️docs/📥️staging/📨️dispatch/🦀️.rs:92`) refuses that.
- The host publishes the camera only as `setCamera` `{camera:{x,y,zoom}}`; nest had `change-camera`, so after pan/zoom a drop was mapped with the stale camera.

## Change (uncompiled, untested)
- `editor-assembly`: `HOST_ACTION_IDS` declared with `action_with`; `canvasPointerUp` Mutation; `change-camera` -> `setCamera` (the config mutation keeps its name).
- `command-enum`, `artifact-editor`: `setCamera` id and nested `camera` argument.
- Layout window tests + `🧫️fixtures/🔣️.json`: each host input is an action (not a command) of the right kind; `setCamera` argument parsing.
- No third-party oracle for this test.

## Follow-up (uncompiled, untested)
- Tool bar (browser): choosing a tool changes only the host's `activeToolId`; nothing reaches `config.active_tool`. The run keeps going across a switch.
- 2D and 3D: `armed(config, view.active_tool_id)` applied in render and command jobs; `tool-*` commands also emit `SetActiveTool`.
- 2D Pin: a click toggles the pin. 2D Add Part / Add Stock: a click creates the command's default size, a drag the dragged size; a new part's first copy lands there.
- 3D: the Pin, Add Part and Add Container tool entries are removed (commands and `p`/`u` remain): the world host selects by itself and no click or tool activation reaches the app. 3D Measure: armed with two copies selected it draws the tape.
- Tried in the browser (unpatched): File > Export Document downloads; Cmd+O opens the picker; a broken file is answered with a notice. A valid import was not tried.
- Chunked imports: the framework reassembles them for typed commands (`ImportStaging`, `🚦️actions/🦀️.rs`); my earlier note that nest cannot was wrong. Tests in 2D and 3D pin this.
- Law tests: 2D layout and 3D layout own what their host wires; 2D tool precedence fixture and pin click.
- `hover: false` not set: the measure tape follows hover moves after a click.
