# Graph window and preview faults (27 December, builds on :8793 and :8794, 1440 x 900)

## 1. Light canvas in a dark shell
The `serve2` engine builds a new `DagHost` on every scene and keeps the default (light) palette; the theme pushed at session start is lost with the first scene. A later appearance change pushes it again and works (checked light, then dark, in the browser). Live already keeps `canvas_theme` across the rebuild; `serve2` lacks it. Ported.

## 2. No connecting lines
Two causes, both in the engine host; the edges are in the scene (the surface label says "6 Nodes, 6 Connections").
- Port ids such as `slot@adjacent-out` are cut to `adjacent-out` for the handle, the wires referencing them were not: no wire found its handle. `🕸️NodeGraph/🦀️.rs` now cuts both (`handle_id`).
- A ring is dropped by the dataflow (acyclic) rule unless the scene declares `capabilitiesJson.wiring = "free"`. Live has that rule in the engine; `serve2` does not, and neither wfc graph window declared it. Both windows declare it now.

## 3. No node names in wfc3d
It is the level-of-detail rule: names are drawn from zoom 0.6 (`compact`); the fit gave 0.529 (`overview`). `openingGraphCameraV1` now opens at 0.6 when the whole graph is still in sight inside the margins there; larger graphs keep the padded fit.

## 4. wfc3d zoomed into one node after a reload
Not reproduced (two loads gave the same camera). Inferred cause: the surface has no size at the first scene, the engine takes the default camera (zoom 1), and `serve2` never frames again. Live already re-frames a view nobody moved (`followingGraphCameraV1`, `viewportFollows`, on resize); ported. A view the person moved or stored is left alone.

## 5. Unreadable slot names in light appearance
One shared place: `📐️Canvas2dHost/🖍️layer-paint` drew every bounds-layer name in a fixed pale slate. Names are now theme foreground over a halo of the theme surface (`drawLayerNameV1`), also for the name list of layers without bounds. Looked at in light: grid2d badges are white on dark cells, readable. The 3D previews of grid3d and wfc3d showed no names; `grid3d` and `wfc3d` 3D text annotations were not measured.

## Patch and rebuild
`graph-window.patch` (15 files, final since 14:26; the release 3 build agent applied it to `serve2`, and a reverse dry run there is clean). Needs: `graph.wasm` rebuilt (engine), the component rebuilt (two wfc windows), the web bundle rebuilt. The web half alone cannot draw the lines.

## Checks
- `cargo test -p semio-os-node-graph --lib` (live): 63 passed, 0 failed; the new adjacency law failed first (0 of 6 wires).
- TS: fit camera 8/0, layer name contrast 2/0 (4.5:1 in both appearances), Canvas2dHost paint 20/0, viewport 6/0.
- wfc2d/wfc3d graph window hunks (`capabilities_json`) and their laws: **not compiled**; the check was stopped so that release 3 has the cargo slot. To run after its link: `repo capacity run --memory=5000 --cpu=2 -- graph-window-wfc-check.sh`.
- Only read, not run: the `serve2` web-surface hunks (`framedRef`, `onCanvasResize`), the theme preservation in the engine (seen working in live code by reading), the reload re-fit in a browser.
- The `serve2` form of the patch was not compiled or type checked.
- My earlier native runs without a capacity grant were cancelled by the memory guard; later runs go through `repo capacity run`.
