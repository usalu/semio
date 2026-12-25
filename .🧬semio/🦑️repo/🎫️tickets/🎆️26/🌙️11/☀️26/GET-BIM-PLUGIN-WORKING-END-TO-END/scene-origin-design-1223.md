# 📍️ Scene origin for the 3D surfaces (2026-12-23)

Fault: the 3D scene carries world positions that end up in 32-bit floats. At 2,600,000 the step is 0.25 m.

## Rule
- The camera lane carries `origin: [x, y, z]` (f64, whole multiples of 10 000 m, absent when zero). Schema: `🪟️window-kits/🌍️world3d/📍️origin/🧬️schema/🔣️.json`.
- Sent: world − origin. Returned: scene + origin. Model, window config (camera, section offset, section box), issues and viewpoints stay in world coordinates.
- The origin is a pure function of the authored model (around the first wall, column or slab, else the first building): every window, user and device agrees, no state, no dependence on visibility or camera. It changes only when that point crosses into another 10 km cell; scene and camera then move together, so the picture does not jump.
- 10 km, not 1 km: fewer cell boundaries, and within 5 km f32 still keeps 0.5 mm.
- Geometry authored far from its building origin: the solid gets an anchor (same grid, in its own frame); vertices are stored minus the anchor, the instance moves by it.
- Shells need no change. React (merged chunks, box tree, section caps, cut-away, shadow frustum, grid datum, ambient occlusion, picking, snapping, measuring) and wgpu only ever see the small frame, so everything they bake is already rebased. A 10 km grid keeps every host grid step aligned.

## The one place for returned positions
- Editor: `✏️editor/📍️origin` applied in `dispatch_on_shown` (worldPointerDown/Move/Up position, setCamera position and target).
- Viewer: `camera_to_world` in `bim_view_reduce` (setCamera).
- Vectors and lengths (gumball deltas, normals, ray directions, measured distances, sun direction) are not moved. Typed coordinates are already world coordinates.

## What is sent relative
| Data | Where |
| --- | --- |
| instances, meshes (anchor) | `render/world`, editor world window |
| camera, fit bounds | both |
| gesture preview lines and points | editor world window |
| section plane | editor world window |
| envelope meshes, instances, markers | envelope overlay |
| structural lines, supports, loads (baked) | structure overlay (origin subtracted before baking) |
| working plane | unchanged: horizontal, only its height matters and the origin has z = 0 whenever the elevation is below 5 km |

`scene_origin` always rounds z = 0. An altitude above 5 km is out of scope.

## New features (not on the live tree yet)
Rule for each: a 3D position goes through `origin.to_scene` (or `placed` for an instance) before it is written or baked.
- 3D: terrain, building pads, foundations: as solids they are covered by `mesh_data`/`instance` with no change. A terrain sent through `terrainJson` must be rebased there. Pins and marks: annotation positions. Section box: stays world in config; rebase only if it is drawn. Sun and ground shadow: direction only, but a ground plane position must be rebased.
- Returned: a pin placed by a click, or a terrain point, arrives relative; add its command to `✏️editor/📍️origin`.
- 2D plan, section, sheet (detail lines, filled regions, insulation, break lines, detail components, tags, angular, radial and diameter dimensions, spot elevation and coordinate, scope boxes, revision clouds, callouts, underlays, keyboard-cursor targets): see below. A spot coordinate shows **map** coordinates from the georeference applied to the f64 model point in the producer. Its text must never be computed from rebased values or in a shell.

## Plan view (2D canvas): same fault, not fixed here
By reading, not measured: the plan and section windows send layer items in model coordinates and the pan as `viewport.x/y`; `📐️Canvas2dHost/🗂️layers-session` translates by the camera and draws the item paths as they are. Canvas path points and the wgpu vertices are 32-bit, so the same jitter applies. Same remedy: an `origin` on the 2D scene (whole 10 km), items and `viewport.x/y` minus it, `canvasPointer*` needs no change (pixels → metres uses the world viewport in the guest), `setCamera` adds it back (the 2D arm of the same function). Keep the plan origin equal to `scene_origin`, so both views agree. Underlays and tool-run traces are in the same frame and must be rebased with the items.

## glTF
`large-coordinates-shared-1223-bim.patch` already stores per-element anchors as node translations and keeps building origins in f64 JSON nodes. That is the same law in the file format; nothing is added here.

## Law
`📍️origin/🧪️tests/🧫️fixtures/🔣️.json` with a second implementation `🐍️.py` (standard library): origin cases; the small house gives the same relative 32-bit vertex data at the origin and at 2,600,000 / 1,200,000, carried by the building or by the element; a ray picks the same element and point. Rust: origin unit tests, far-versus-near scene test in `render/world`, returned point and camera test in `✏️editor/📍️origin`.
