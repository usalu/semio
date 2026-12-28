# Block 2D example pick journey

This journey is specified against the actual `hexagonal-cut-concrete-forest-left` example and the React Canvas2d host. It is not yet a browser acceptance result: no compiled Block release was available to mount and verify selection propagation. The example DSL and independent Three.js distance oracle are exercised by `🧪️block2d-pick.test.ts`, driven by `🔣️block2d-pick.json`. Run:

```sh
repo tools exec --light bun -- test './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END/🧪️block2d-pick.test.ts'
```

Receipt `20261227T025007881Z-94358-4iqnh2`: 1 test, 7 assertions, passed. The test reads the actual example DSL and checks all 11 handles, the camera, the nearest-handle ordering against Three.js `Vector2`, and the actual `pickSelectArgs` result. An initial run omitted `./` and was safely refused before execution (receipt `20261227T024959800Z-93872-4tox0w`).

## Authored browser journey

1. In a fresh desktop context, navigate to `/block2d/?example=hexagonal-cut-concrete-forest-left` and wait for `[data-surface-id="block2d.play.canvas2d/board"]:visible canvas`. The example declares camera `(230.7, 93.5, 2)`; the host maps world to local CSS pixels as `(width/2 + (x-camera.x)*zoom, height/2 + (y-camera.y)*zoom)`. Avoid assuming the origin is initially visible.

2. With a canvas at least 275 CSS px wide and 140 px high, execute two left-button drags entirely inside it, each from local CSS `(12,12)` to `(242.7,105.5)`. The host sets camera to `start - pointerDelta/zoom`, so the combined drag `(461.4,187)` centers world `(0,0)` when the declared camera is the actual initial camera. Observe the canvas bounds rather than assuming a fixed panel width. Wait for the input gesture to settle; do not use this arithmetic if a retained view has replaced the example camera.

3. Click local canvas point `(canvasWidth/2, canvasHeight/2 - 10)`, corresponding to world `(0,-5)` at zoom 2. The example’s handle radius is 0.36 and projected glyph radius is 4 world units, so its 11 circles substantially overlap; this point is outside all their glyphs and uniquely nearest to `h0`. The actual host helper produces `interactionSelect` with domain `handle`, target `[{granularity:"handle",id:"handle:h0"}]`, merge `replace`, method `pick`. The background part has role `overlay`, so it is excluded from picking.

4. Open the Artifact/Document panel and its default-open `Handles` / `Griffe` section if necessary. Observe `[role="treeitem"][data-ui-node-key="handle:h0"]` and wait for `aria-selected="true"`. The document tree authors this stable key and shares the `handle` interaction domain with the board. The actual row label is its handle kind `b-l`, which is not unique, so select by the authored key rather than by label. The section may need scrolling or expansion because tree rows are virtualized.

The selected tree row is the meaningful cross-component observation; a temporary canvas highlight alone does not establish that the domain action reached editor state. The browser journey still needs execution against the accepted release, including confirmation that the selected example initializes with the declared camera and that the row is mounted and updated. No claim is made that it passed.

The executable Playwright check is `🧪️pages-pick.ts`. On the served release candidate, run `repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END/🧪️pages-pick.ts' http://127.0.0.1:<port>/ chrome`. It waits for the authored tree row before the gesture and checks that the pick changes its accessible selection. This is supplementary to the three-editor boot smoke.
