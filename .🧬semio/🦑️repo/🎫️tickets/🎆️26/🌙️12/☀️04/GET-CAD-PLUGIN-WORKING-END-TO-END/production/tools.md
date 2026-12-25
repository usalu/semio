# 🧰️ Modelling tools in the Rust CAD editor (2026-12-24)

Nothing was compiled. No Rust or TypeScript ran. Everything about Rust behaviour is by reading.

## Run

| Check | Result |
|---|---|
| `T/simulate-interaction.py --check` on the 23 new assets | 23 pass, 0 errors, 11 warnings (pyramid and prism share a state graph; repeated expressions with loop variables) |
| Scripted run of all 37 fixture cases through the independent simulator | all reach a committable state with the expected commit parameters |
| `🧪️modelling-tools/🐍️oracle.py` (stdlib closed forms) | 37 cases agree with the fixture |
| `🔮️opencascade.mjs` (brepjs-opencascade) | 30 of 30 measured cases agree; no OCC body for: solid consumed, the three arrays, chamfered offset, two-sided offset, offset too far |
| `🔑️unique-keys/🐍️.py` | 94 interactions, 0 defects |
| `T/crate-source-size.py` | **over the limit, see below** |

## Blocker for the coordinator

`semio-s-artifact-cad-cad-interaction-commits` is 273,719 bytes (limit 262,144). My three new modules are about 43 KB of it, so this task causes the overrun. It affects the browser build's source limit. I did not split the crate: the clean split is the scene layer below commits (`prepared-interaction-scene-crate.py`, unreviewed), and other agents were editing those files. A crate above commits does not work as is, because `perform` and the preview (`🧮️edits`) call the tools. `semio-s-artifact-cad-cad-editor` is also over (286,430); I did not add to it.

## Tools

`E` = `ANY/✏️editor/⚙️engine/🕹️interaction`. Assets are in `spatial.shape/🕹️interactions`. "Live" = the kernel result preview (`result` item) shows what the commit builds; every tool also has its own drawn preview, snapping on picks, typed values, refusals in EN and DE. Press-drag-release was not added: I saw no landed drag gesture in the engine when the assets were written.

| Asset (key) | Commit | Kernel function | OCC / oracle | Live | Untested or limited |
|---|---|---|---|---|---|
| 🐚️shell (sh) | `solid.shell` | `shell`, new `drawn_face_sync` | agree | yes | face picking against the real mesh; openings only on flat faces without holes |
| 🎈️solidOffset (so) | `solid.offset` | `offset_solid` | agree | yes | drawn preview is the bounding box |
| 📐️draft (df) | `solid.draft` | `draft` | agree | yes | pull direction is always +Z; angle typed only |
| 🏺️revolve (rv) | `solid.revolve` | `revolve` | agree | yes | open curve → surface by revolving the closed-up profile and keeping the faces on the curve (new, unrun); spline and ellipse profiles are refused by the kernel; angle typed only |
| 🚿️pipe (pi) | `solid.pipe` | `sweep` | agree | yes | polyline and spline paths (the kernel may refuse corners) |
| 🍦️cone (cn) | `solid.cone` | `revolve` of the profile | agree | yes | |
| 🍩️torus (to) | `solid.torus` | `torus_prim` | agree | yes | |
| 🔺️pyramid (pd) | `solid.pyramid` | `convex_hull` | agree | yes | |
| 🧀️prism (pm) | `solid.prism` | `convex_hull` | agree | yes | |
| 🧻️tube (tu) | `solid.tube` | `cylinder_prim`, `cut` | agree | yes | |
| 🚃️arrayLinear (al) | `transform.copy` (existing) | none | closed form | no | ghost boxes |
| 🌸️arrayPolar (ap) | `array.polar` | existing rotate copy | closed form | no | vertical axis only; ghost boxes are not turned |
| 🧮️arrayGrid (ag) | `array.grid` | none | closed form | no | XY grid only |
| ▭️rectangle (rr), 🎯️rectangleCentre (rc), 📏️rectangle3Points (r3) | `curve.ring` | line wire | agree | no | |
| ⬡️polygon (pg) | `curve.ring` | line wire | agree | no | |
| 🥚️ellipse (el) | `curve.ellipse` | exact rational spline from `CurvePiece::as_spline` | agree | no | whether `face_from_wire` accepts it |
| 💊️slot (sl) | `curve.slot` | lines and arcs | agree | no | |
| 🧬️helix (hx) | `curve.helix` | `helix_curve`, `spline_piece_sync` | agree (1e-3) | yes | |
| ↔️offsetCurve (co) | `curve.offset` | own code (lines, arcs, circles; sharp, round, chamfer; both sides) | sharp and round agree | yes | no global self-intersection check; splines refused |
| 🟦️planarSurface (ps) | `surface.planar` | `face_from_wire`, `cut` for holes | agree | yes | islands inside holes |
| ✂️trimSurface (st) | `surface.trim` | `cut`, `intersect`, `split` on sheets | agree | yes | surface or solid cutters have no fixture case |

**Surface extend: not added.** I found no kernel operation for it. It needs surface parameter extension with rebuilt trim curves (analytic surfaces are moderate, NURBS is a new algorithm).

## Where the code is

- New: `E/🧊️solid-tools`, `E/✏️curve-tools`, `E/🟦️surface-tools`; `commits` has one arm per tool.
- Edited: `E/🧮️edits` (one `Tool` request for the live preview; it runs the kernel call in **one unsliced step**, so shell and offset have no progress or cancel while running), `E/🚫️refusal` (14 reasons), `E/⌨️typed` (value names, unitless counts), interaction schema (action pattern), BREP `⚙️engine` (`drawn_face_sync`, re-export of `PointClassification`).
- Catalogue: the four shape catalogues and 15 new typologies (also added to the Polyline typology). The spatial-shape extension manifest only lists stat and property computers, so it has no per-tool entry to add.
- Tests: `E/🧪️tests/🛠️modelling-tools/🦀️.rs` with `🧫️fixtures/🛠️modelling-tools/`; `🔬️unit` counts updated (69 shape, 94 total) and its drive law accepts the new fixture; `unique-keys` expects 94.
- `T/simulate-interaction.py` knows the new actions.

## Not checked

The TypeScript engine does not implement the new commit actions, and its tests over all assets were not run. The React host was not looked at. The counts 69 and 94 include tools other agents added today.

## Follow-ups (same day, still nothing compiled)

This section replaces what the text above says about one unsliced kernel step, missing drag, spline refusal and the self-intersection limit.

1. **Staged kernel calls** (agreed with `a96589f17c6c7ec91`, who builds no second mechanism). `solid.shell`, `offset`, `draft`, `revolve` and `pipe` are `solid_tools::begin` / `proceed` around `BrepOperation` jobs. `EditJob` (`Work::Tool`) slices them for preview and window commit, with progress and cancel; a session without a window drives the same steps synchronously (`solid_tools::run`). `perform` no longer routes `EditRequest::Tool` through `EditJob`, which would have recursed. Picking faces, closing a revolve profile and filtering the faces of an open revolve still run inside one step. The other tools remain single calls.
2. **Press, drag, release** (`"release": "click"`): rectangle (all three), polygon, ellipse, slot, cone, torus, pyramid, prism, tube, linear and grid array. Polar array has one pick only, so no drag. Height states have none, as the box's.
3. **Curve offset**: the raw offset is cut at every crossing, and only parts as far from the original as asked are kept, so local and global loops go and a shape can fall apart into several curves. Splines are offset as lines within 1 mm (`SPLINE_TOLERANCE`), measured against the spline flattened to 0.1 mm; the result is a polyline, not a spline. New cases: a notched outline splitting in two, and a Bezier arch; OpenCASCADE agrees (32 of 32 measured cases now, 39 cases in the fixture). A python mirror of the Rust algorithm gave the oracle's lengths for the square (all corner styles), the L, the notch, over-inset and the spline; the mirror was scratch and is not the Rust.
4. **Inspection panel**: it shows no dimension rows (width, radius, height) for any primitive, so there is nothing per type to add. The new results show the same rows (name, type, position, rotation, scale, flags, layer). Position would have read 0,0,0, so solid, revolve, pipe, planar and trimmed results now stand at the low corner of their bounds with local geometry (`solid_tools::anchored`), as boxes do. Other derived results (booleans, extrusions, loft, sweep) still store origin 0 with world geometry, so `CommitScene::bounds` places them wrongly unless they start at the origin (read, not run).

Open: the crate size overrun waits for the split by `a57f16826189d63b4`. The tools build along world Z, not the active construction plane (not checked how the plane treats their points).

## Second follow-ups (still nothing compiled)

1. **Origin and bounds of computed results.** `results::derived_results` now moves each shape so that its topology is about the low corner of its bounds and sets the object's origin there; `wires::curve_object` does the same for every curve. This covers booleans, split, trim, extrusions, loft, sweep, network, explode, curve edits and my tools (my `anchored` helper is gone). `local_results` keeps the old behaviour for bodies already in an object's frame (fillet/chamfer, hosted openings, shell/offset/draft). Zoom-to-selection was already right (it places the mesh); selection bounds, snapping by extent and the inspector's position were not. `🧾️commits` now adds the origin when it reads curve topology back. Test: five commits far from the origin check origin, scene bounds, placed mesh bounds, a picked face and a corner snap (`far` in the fixture). The test reproduces the zoom computation; it does not call `cad_object_bounds`. Existing tests that expect origin 0 for computed results may need the same change; I did not run any.
2. **Construction planes.** The engine already runs in the plane's frame (`work_plane`), and with local topology every outcome is placed by `outcome_to_world`, so no tool code changed. Previews of parts and result edges are turned into segments before `preview_to_world`, so they tilt too (read). `tilted` in the fixture builds box, cylinder, sphere, circle, line, cone, torus, tube, pyramid, prism, rectangle, polygon, ellipse and slot on a 30° plane and compares world bounds with python. Not covered per kind: revolve, pipe, shell, offset, draft, arrays, curve offset, helix, planar and trimmed surfaces.
3. **Editable parameters.** The inspection panel has a section of number rows (`patchSelection`, field `shape.<name>`), one history step per edit, rebuilt under the same id. Box and plane (width, depth, height), cylinder (radius, height) and sphere (radius) read the extent, as long as the object has no topology of its own. Cone, torus, tube, pyramid and prism record their parameters in the element's `cad.attributes` (`shape`); any other reshaping (shell, fillet, boolean) drops that record, so the rows disappear. Move and rotate keep them; a scale stays on top of them. Refusals use the tool's reason as a `cad.shape.<code>` notice, EN and DE. Arrays are independent copies, so there is no count to edit; pipe and revolve have no rows (they depend on picked curves). Fixture: 13 edits (`parameters`). The panel, the command and the notice path are by reading only.

**Crate split.** `a57f16826189d63b4` is splitting `cad-interaction-commits` now. My modules stay in it; I made `construct::own_frame`, `construct::own_place` and `transforms::flag` `pub` for them and told that agent. `parameters`/`reshape_parameter` live in `solid_tools`, so this round added no module to `commits`.

## Inspection panel polish (for guest build 4; nothing compiled)

- **Numbers.** Every numeric row is a text field showing three decimals with unit ("1.250 m", "1,250 m"; angles two decimals with °; scale and counts without unit). Entries take a point or a comma, with or without the unit. An entry that equals what is shown changes nothing, so the stored value stays exact.
- **Editable.** Label, Position X/Y/Z, Rotation X/Y/Z (degrees about the fixed X, then Y, then Z), Scale X/Y/Z (must be above zero), dimensions, and Hidden/Locked as switches. One history step per edit. A locked object refuses label, placement and dimension edits (`cad.object.locked`); non-numbers are refused (`cad.object.not-a-number`), both EN and DE. Scale is offered for every object; rotation and scale act about the object's origin, its low corner.
- **Order.** Name and type, dimensions, placement, layer/node/colour/material, state, measured (length or area; volume and surface area of solids; bounds size), folded Details (Id, Slot, Primitive). With several objects the Ids list is a second folded, windowed section after Details, not inside it.
- **Several objects.** Shared values are shown; differing ones are empty with "Mixed"/"Verschieden" (pickers get a "mixed" item that does nothing). Edits reach all selected in one step. Dimension rows appear for parameters every selected object has. A switch of a mixed flag reads "(Mixed)" and off. A mixed colour shows the unset colour. Measures show for one object only.
- **Tests.** `🔢️entries` fixture and python oracle (run, agrees): formats, parsing, Euler angles. Unit tests in the inspection panel's test file for that fixture, field order and decimal mark, and the mixed view; the windowed-ids law now expects two rows in the object group. No test drives the edit command itself (locked, unchanged entry, multi-object edit): read only.
- **To check in the running build.** Whether the host commits a text row on blur when nothing changed (handled either way), how a closed section and a placeholder look, and the cost of measuring a large solid on each render (it is computed per render, not cached).

**Before the freeze (nothing compiled).** Measures are no longer computed per redraw: the panel keeps them per object by geometry identity (shape fields plus the owned mesh address, or the composed pane for raw primitives; position is not part of the key), at most 64, filled only when the measured section is built. This replaces the "not cached" note above. New tests: one object drawn three times is measured once (`cad_measures_computed`), and `📋️visibility-and-clipboard` drives `patchSelection` through the editor: unchanged entry is no history row, two walls move and undo in one step, a locked wall refuses the whole edit. Neither has run.
