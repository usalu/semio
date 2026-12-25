# 🔭️ Section box and building placement: second reading (read only, nothing compiled or run)

Paths below are under `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`; line numbers are those of the frozen tree.

## The given patch (`section-box-placement-1224-ccx.patch`)
Already in ccx (`patch -R --dry-run` applies cleanly), not applied again. Put into live by hand.
- Order is right: the plan box is rotated about +Z, then translated by the building origin (forward, building to world, the same as `world_corners`, `🖌️render/🧊️world/🦀️.rs:214`). `placement.z` is the site datum (`absolute_elevation - elevation`) and `base`/`top` already contain the storey elevation, so no level is counted twice. The box of the four turned corners is conservative for a turned building, like `in_box` over solids.
- Both uses are covered: `shows` is the only rule for delete/move/copy/select-all in 3D (`✏️editor/📋️clipboard/🦀️.rs:72`); what is drawn already used world bounds (`visible`/`in_box`).
- By reading it compiles: `placement_of(&ModelSnapshot, &str, Option<&StoreyLevel>)` (`🧬️schema/💡️inferences/🧊️element-solids/🦀️.rs:299`) and `levels_of` use the same `StoreyLevel`.

## Same fault elsewhere: found and fixed (both trees)
The 3D gesture path took the world ray hit as plan coordinates of the building:
- 3D pick on the plan linework and the drag that follows (`✏️editor/🧵️gestures/🧭️session/🦀️.rs:303`), every 3D drawing tool (walls etc. written shifted by the origin and turned the wrong way), fed from `✏️editor/🧵️gestures/🦀️.rs:702`.
- Column base/top drag: camera in world against column position in plan (`✏️editor/🧵️gestures/🦀️.rs` `eye_of`, `🎯️select/🦀️.rs:265`).
- Structural tools placed the hit a second time (`🦴️structure/🦀️.rs:17`), right in the plan, wrong in 3D.
- Preview marks and the ray working plane ignored placement and site datum (`🧊️world/🦀️.rs` `preview_items`, `engaged`).

Fix: `to_plan`/`to_world` in the 3D window module; `grounded` turns the ray hit into plan coordinates once, before `pointer_of`, in `run`, `run_context`, `run_trail`; `eye_of` turns the camera; `preview_items` and the working plane use `to_world`. Law: `the_3d_window_draws_in_the_plan_of_the_building_where_it_stands` (gestures unit tests). Not covered by a law: `eye_of` and the working plane height.

## Checked and right
- Plan crop: element extent and crop both in plan coordinates (`✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️plan/🦀️.rs:202`); plan linework crop likewise (`🧬️schema/💡️inferences/🖼️view-linework/🗺️plans/🦀️.rs:50`).
- Section/elevation depth and crop: plane, extent and solids in building coordinates (`📐️section/🦀️.rs:305`, `📐️section/🎯️pick/🦀️.rs:224`, `🖼️view-linework/🏛️vertical/🦀️.rs:110`).
- Plan and section marquee and click: drawing coordinates against the drawing (`🎯️select/🦀️.rs:512`). 3D marquee and click of the host act on placed instances.
- Clash sets test world meshes (`🧬️schema/💡️inferences/🧨️clash-sets/🦀️.rs:98`), so the clash section box and camera are world (`✏️editor/🎮️commands/🤝️coordinate/🦀️.rs:141`); viewpoints store and restore world values (`:205`). The box was right; the reader of it (`shows`) was not.
- Diagnostic clashes compare bodies of one building in its own coordinates (`🧬️schema/💡️inferences/⚠️diagnostics/💥️clashes/🦀️.rs:126`).
- Scope boxes are authored and drawn in building coordinates; they do not crop a view. Sheet viewport crops are view coordinates. A camera view's `section_box` field is stored and validated but no drawing or window reads it.

## Not fixed (other owner)
Nothing needed in `📌️panels` or `🖥️play-app`.

## 📦️ What the published component stored (read of `/Users/ueli/.frz/bim-1223e`, nothing run)
Wrong elements were **stored**; the marks looked right, because marks and ray hit used the same unplaced numbers (`🧊️world/🦀️.rs:172-197`). Paths under `✏️editor`.

Three misses, all in one place: `pointer_of` hands the world hit on as plan coordinates (`🧵️gestures/🦀️.rs:687`; `z` dropped at `🎮️commands/🌍️world-pointer-down/🦀️.rs:51`), and the plane the host casts on sits at `level.elevation` without the datum (`🧊️world/🦀️.rs:197`; used by the host, `🌐️World3dHost/📐️working-plane/🟦️.ts:25`).
- **origin**: the hit is not moved back.
- **rotation**: the hit and every drag vector are not turned back.
- **elevation** (site + building): the ray meets a plane off the real floor, so `x, y` shift under any oblique view. The demo has site elevation 100 (origin 0, rotation 0), so this hit the shipped demo too.

| Action | Stored | Missed | Where |
|---|---|---|---|
| Wall, slab, column and other 3D drawing | wrong place | origin, rotation, elevation | `🧵️gestures/🦀️.rs:687`, `🧊️world/🦀️.rs:197` |
| Placing a window or door | refused or wrong host/offset | origin, rotation, elevation | same, host search on plan coordinates |
| Column base/top drag | end usually not gripped, so nothing or the whole column moved; if gripped, wrong height | origin, rotation, elevation | `🧵️gestures/🦀️.rs:994-996`, `🎯️select/🦀️.rs:261-265` |
| Move drag of the selection | wrong vector | rotation; elevation (too long under perspective); origin cancels | `🎯️select/🦀️.rs:645-653` |
| Sliding an opening | wrong offset or host | rotation, elevation; origin cancels | `🎯️select/🦀️.rs:649-652` |
| Wall end, corner, edge, route handles | handle missed, so the whole element moved instead of reshaping | origin, rotation, elevation | `🎯️select/🦀️.rs:567-603` |
| Structural support/load | wrong or no member: placement applied to a world point a second time | origin, rotation (twice), elevation | `🦴️structure/🦀️.rs:17-19` |
| Picking and marquee by the host | right (placed instances) | none | — |
| Pick by the gesture on a press | wrong or nothing | origin, rotation, elevation | `🧭️session/🦀️.rs:303`, `🎯️select/🦀️.rs:597` |
| Delete/move/copy/select all with a section box | wrong set | origin, rotation, site elevation | `🧊️world/🦀️.rs:97-104` |

Typed coordinates and the 2D windows are not affected.

## 🧪️ Added laws (both trees, not run)
- `a_column_dragged_in_3d_in_a_placed_building_stores_what_it_stores_unplaced_and_returns` and `the_working_plane_stands_on_the_floor_of_the_placed_storey_so_drawing_stores_the_unplaced_coordinates` (gestures unit tests): origin, 30° rotation, building and site elevation.
- Numbers: `🧪️tests/🧫️fixtures/🏗️placed-building/🔣️.json`, written by `placed-building-oracle.py` (numpy) in this folder.
- Code for them: `working_plane` in the 3D window module; `eye_of` is now public. This closes the two gaps named above.
