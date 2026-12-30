# Section plane and distance measuring in the 3D viewport: design and state (27 Dec, implemented)

Paths below are under `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/`.

## What exists (by reading)

| Piece | Where | State |
|---|---|---|
| Section contract (`origin`, `normal`, `cap`) | Rust `📏️world3d-modelling` `World3dSection`, scene field `modellingOptions.section` | live and release27 |
| Clipping, stencil cap, cut outline, click filtering | `📏️modelling/🟦️.tsx` `World3dSectionClip` | live complete; release27 shell draws the cut but picking ignores it (patch 18 removed the arguments) |
| A producer of a section | CAD editor config (`section_axis`, `section_offset`, `section_flipped`) | CAD only; procedural never sets `modellingOptions` |
| Dimension drawing (two points, offset, screen-sized text) | `World3dDimension`, `World3dAnnotationProjector`/`Overlay` | live and release27 (both lanes in the scene) |
| Picking a world point with vertex and edge snapping (10 px, 8 px) | `🎯️tool-pick/🟦️.ts` `world3dToolPickResolve`, returns `point` | used by tool pick requests only; ignores the section |
| Per-window retained view state | `🪟️window-view-store` | camera only |
| Measuring tool | none | missing |

## Smallest clean shape

Both are looking tools, not document edits: ephemeral, local-only view state per window, no mutation, no Rust, domain-neutral, so every 3D editor gets them. No persisted schema changes.

### Section plane
- A "Section" toggle in the viewport's view controls; open: axis X/Y/Z, position slider over the content bounds (with a number field), flip, cap on/off.
- State `{axis, position, flipped, cap} | null`; a pure `sectionOfControl(state, bounds): World3dSection`. It overrides `modellingOptions.section`; off means the scene's own section (CAD keeps working).
- Everything downstream exists. Keyboard: the slider and fields are focusable, Escape closes; en/de strings in the table of `📏️modelling`.
- Law table: control state plus bounds gives origin and normal; the oracle is `three.Plane`.
- TypeScript only.

### Measure distance
- A "Measure" toggle; while on, a press is taken by the tool (before selection, not while orbiting): `world3dToolPickResolve(instances, meshes, pointer, ["vertex","edge","face"], project)`.
- State: none, first point, two points; hovering shows the live second point, Escape clears, a third click starts over.
- Result drawn as a `World3dDimension` appended to the local annotation layer; text formatted with `Intl.NumberFormat` of the UI language, plus dx, dy, dz in a live region.
- Reducer is pure (`measureStep(state, event)`), law table checked against `three.Vector3.distanceTo`.
- Points cut away by the section must not be picked: give `world3dToolPickResolve` an optional plane filter.
- TypeScript only. Unit: the scene carries none, so the value is shown in model units; a unit label would need a new scene field (Rust).
- Keyboard-only picking of points is not covered by the pointer flow. Needs a "from vertex to vertex" list or the selected two vertices as input: take the current selection when it is exactly two vertices.

## Not TypeScript only
- Saving a section or a measurement with the view or sharing it with other users (config or presence schema, mutations, Rust).
- The native wgpu viewport.
- A unit label.

## Release shell
Both would ship as further `shell-release-next` patches. Section also has to restore the section filtering of picks that patch 18 removed.

## Size estimate (my own working time)
- Section: 3 new or touched files plus host wiring, about 200 lines with tests, about 30 minutes including the release patch.
- Measure: about 250 lines with tests, about 45 minutes including the release patch.
- Neither needs a Rust compile. A browser check is needed afterwards for hit feel and the controls' layout, which I have not included.

## Built (27 Dec, evening)

- Live: `🌐️World3dHost/✂️section-tool/` and `📐️measure-tool/` (source, law tables, tests), host wiring, `keeps` filter in `🎯️tool-pick` and its hook, two fixes in `📏️modelling` (redraw when the plane moves; hovering no longer blanks the annotation overlay), two suites registered in the renderer vitest config.
- Controls: labelled buttons "Section"/"Schnitt" and "Measure"/"Messen" in the viewport's top-right rail; keys `x` and `m` on the focused viewport; Escape ends the active tool (measuring first); the Section button again removes the cut; "Clear measurements" removes all.
- Neither tool sends a command, so no evaluation starts. Hover snapping pauses while a button is held and runs at most once per frame.
- Release: patches 45 and 46 in `shell-release-next`, without 44. 45 also restores section filtering of clicks, marquees, context menu and tool picks.
- Tests: live World3dHost suites 295 passed, 33 failed; the same 33 fail with the tools removed. Release clone: 164/2 with 45, 170/2 with 46; the same 2 fail without.
- Limits: measurements keep their world points when the model changes; hover snapping walks every triangle, so very large meshes may lag while pointing; choosing points needs a pointer; not type-checked, not seen in a browser; no wgpu viewport.
