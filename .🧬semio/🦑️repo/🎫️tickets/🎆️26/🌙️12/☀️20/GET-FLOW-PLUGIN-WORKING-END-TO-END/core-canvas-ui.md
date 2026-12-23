# 🕸️ Canvas UI (browser side of `flow-canvas-design.md`)

**TypeScript suites run on 2026-12-22** (`ts-tests.sh`); no type check, Rust build or check in a live app.

- NodeGraph: all suites pass, except that `keyboard-connection` and `hover/async-pointer` do not load under bun (`importOriginal`); with a temporary scratch shim they pass 4/4 and 9/9. `renderer-twins` 27/27, `renderer-types-and-forms` 28/28.
- Fit graph is capped at 8 in React and, through `DagGraphState::set_camera`, in wgpu; the fixture (`fitAction.zoomMax`), the Rust camera-fit test (crate `semio-framework-canvas-camera`, not built) and the Python oracle (9/9) say the same.
- Layout check: `canvas-layout-check.ts <origin>` (self-test `--self-test`: 9/9 planted faults, none false). It reads `dagLayoutProbe` from the label canvas. The 2,000-node frame timing loads the graph by paste and has not run against the app.

## Written

| Area | Where (`NG/`) | What |
| --- | --- | --- |
| Camera | `🎥️camera` | zoom 0.05..8; two-finger scroll pans; pinch and Ctrl/Cmd+wheel zoom in proportion about the pointer; mouse wheel zooms; LOD pinned during a zoom gesture; reveal of the focused node clear of the minimap |
| Keys | `⌨️keymap`, `⌨️flow-keys` | `+ - 0 Shift+0`, Alt+arrows, Delete, Ctrl/Cmd A and D, `F` `/`, Menu key and Shift+F10, Enter opens a slider's exact value or a note's text |
| Drops | `🧲️placement` | dropped, added and spotlight-inserted nodes take a free spot; an unwired node dropped on a wire is inserted in the same undo step |
| Labels | `🔤️canvas-labels` | the v1 row frame, shared advances, `MapLabelSans`, no browser-side shortening |
| Accessibility | `♿️outline` | hidden node, port and wire list; visible problem list leading to the node; translated align buttons |
| Extensions | `🧩️extension-texts`, spotlight | translated operator and channel names; one row per extension diagnostic |

## Not done

- Copy, cut, paste; make, open (path bar), rename, dissolve cluster. They need guest commands. A command touches the command enum, app assembly, play-app routing, publication contracts, retained codecs, package mirrors and verb-count fixtures, which could not be built here. Cut was not shipped without paste.
- Switch, choice, colour and date editing of operator inputs: no existing command sets a neuron parameter. Choice translations are therefore not shown.
- Wire dropped on empty space opening a filtered search; dragging a connected end to reconnect (engine).
- Extension texts and diagnostics in the side palette (only canvas spotlight and outline).
- Measured-text layout check in the browser, `ctx.measureText` within 1 px, axe run on the live page, contrast check, 2000/10000-node benchmark, pictures, the playground look.
- Node port and wire keyboard focus beyond the hidden list; Ctrl/Cmd+Z is left to the shell and was not verified.

## Needed from others

- Engine: the label frame v1 in the built wasm (the old painter is gone); the slider overlay (`sliderOverlayStateJson`) still draws its own number button left of the slider, beside the new `value` row: publish no DOM readout geometry or say which one stays; hit test for wire ends; a wire-drag-ended-on-nothing result.
- Flow host or core: `nodeGraphEdit` rows or commands `paste`, `makeCluster`, `dissolveCluster`, `renameCluster`, `setNodeParam`; a subgraph scene for opening a cluster.

## Presentation, selection layout, view shift (2026-12-22)

- Flow wasm ABI 2612 `setPresentation`, 2613 `reorganizeSelection`, 2614 `viewShiftClearingJson` (not built). Browser: `NodeGraph/🪟️view-tools` (Shift+L and context menu, en/de). Native shell: presentation only.
- Vitest without the repository runner: needs `SEMIO_VITEST_POLICY` and `SEMIO_TEST_LEVEL=long`; `keyboard-connection` and `hover/async-pointer` pass that way.
