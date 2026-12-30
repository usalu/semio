# Pinned World3d mounted camera verification

After the release owner applied the camera overlay under lock, `pinned-world-camera-mount.test.tsx` mounted the actual pinned `World3dHost` with its real seven host/core hooks and the real UI keybinding hook. Focused `ArrowRight` was prevented, changed the `data-viewport-camera-json` camera, and delivered a real debounced `setCamera` action when the selection was interactive. After rerender with a passive selection, focused `ArrowLeft` also moved the local camera; no `setCamera` action was emitted. The latter follows the existing pinned `dispatchSettled` gate, which suppresses `onAction` when `selection.interactive === false`. The separate neutral camera fixture covers command overrides, text targets and modifiers.

The fixture uses the existing live keyboard-capture mock strategy for R3F, its world canvas and terrain rendering. React is deduplicated because the ticket and pinned workspace resolve distinct installations; pinned R3F is explicitly addressed so its mocked hooks apply to the pinned graph. That path is specific to this retained installation. R3F primitives are rendered as DOM elements and may produce expected casing/Three-instance warnings. The actual graphical canvas, GPU, browser focus behavior and final packed candidate are not tested here. The real pinned `@semio-tech/ui-react` barrel also imported `useUiKeybindingsByControlId` successfully as a function in a direct Bun check. `World3dCameraSyncContext` defaults to true; the real shell supplies a value from `allowsWorld3dCameraSync(app)`, and its false value intentionally suppresses camera persistence.

```sh
repo tools exec --light vitest -- run --config './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/pinned-world-camera-mount.config.mjs'
```

The final run passed one test. No pinned file was modified by this fixture. Earlier attempts exposed duplicate React installations and an expectation that ignored the passive-selection dispatch gate; the final configuration and assertion account for both.

The optimized Pages candidate passed the real WebKit Model controls and focused keyboard orbit journeys at 09:25 UTC. The keyboard step ran in 19.172 seconds and verified an actual canvas image change under four arrow inputs. [WebKit release journey](🗑️generated/release-1226/final-released/webkit/report.json).
