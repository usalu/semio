# 🧊️ Lane C in `~/.frz/ccy`: large coordinates (row 9), view graphics in 3D (row 4) (2026-12-24)

**Not compiled. No cargo, build or Rust test ran.** Checked: the changed `.rs` files parse (`rustfmt`); the two Python oracles pass (rebasing with numpy, sun and look cases).

`A` = BIM `🪆️subsets/✳️any`, `E` = `A/✏️editor`.

## Row 9: large coordinates

Design: what leaves the model in 3D is stated relative to an anchor. Stored data (camera, section plane and box, viewpoints) stays in model coordinates. A model whose first authored point is within 4096 m of the origin has no anchor and behaves as before.

| Area | Where |
| --- | --- |
| Anchor, building split, shifted `f32` positions | new `A/🧬️schema/💡️inferences/🧊️element-solids/⚓️rebase` (in the `diff` crate, no new dependency) |
| 3D scene (editor, viewer): meshes, instances, camera, fit, section plane, pins, preview, envelope and structural overlays | `A/🖌️render/{🧊️world, 🌡️envelope, 🦴️structure}`, `E/…/🪟️windows/🧊️world (+🌡️envelope)` |
| Host reports back | `setCamera` (editor command, viewer `in_model`), `worldPointerDown/Move/Up` (`gestures::grounded`) |
| glTF | `A/🚪️io/📤️export/🧊️gltf/🌳️scene`: rebased building node and vertices, anchor in scene `extras.origin` |

Laws: `⚓️rebase/🧪️tests` (fixture + `🐍️.py`); glTF `a_georeferenced_house_is_written_relative_to_its_anchor`.

Also fixed on the way (changes behaviour for a model with a building origin, rotation or site elevation):

- 3D pointer points were used as building coordinates without conversion; gesture marks and the column height camera likewise.
- The 3D working plane and preview used the storey elevation without the site and building datum.
- Structural overlay instances used `mesh`/`name` instead of `meshId`/`label`.

## Row 4: view graphics in 3D

- The followed view (window measure "view graphics") now gives override colour and halftone to the bodies (object style, category, filter, element override, template). `look_of` in the world window, `Look` in `A/🖌️render/🧊️world`. Line weight, dash and hatch have no 3D form.
- The mesh cache keeps one mesh per element and look, so two windows that follow different views do not share colours.
- Pin marks in 3D and section already existed in the editor (`pin_markers`, `pin_marks`); they are now rebased. Nothing else was needed.
- Laws: `the_graphics_of_the_followed_view_colour_and_halftone_the_bodies`, `a_look_shades_a_group_as_the_committed_cases_say` (`🧫️fixtures/👓️look`, computed by hand in `🐍️.py`).

## Not covered

- The read-only viewer follows no view, so it has neither view graphics nor pin marks.
- The anchor is per model: parts more than a few kilometres apart from the first authored point lose precision again.
- IFC, gbXML and other exports keep absolute coordinates (text or doubles).
- `section_box` is compared with building-local element extents in `shows` (not changed, seen while reading).

## For the coordinator

- New dependency: `semio-s-artifact-bim-model-graphics` in `E/🎭️modes/✏️edit/🪟️windows/🧊️world/📦️packages/🦀️rust/Cargo.toml` (edited; lock files are not).
- No new crates, no framework patch. The `loops`/`mesh` framework patch of `large-coordinates-1223.md` is still separate.
- Changed signatures: `render::world::{mesh_data, mesh_text, mesh_fingerprint, SolidCache::named}` take a `Look`, `meshes_json` a look function, `instance` the anchor; `section_options`, `structure::overlay` take the anchor; `envelope::mesh_of` a shift.
- No changes needed in other lanes. New callers of these functions in other lanes must pass the new argument.

## Second reading (2026-12-24)

Read only, nothing compiled or run (`rustfmt` parse check of the edited files). Scene, camera, fit, section plane, pointer events, preview, working plane, pins, envelope and structure overlays, viewer camera and the mesh cache agree on one anchor; nothing is rebased twice; presence carries only 2D poses; bodies follow the view's overrides (revision and followed view are both in the scene key). No crate cycle from the new `graphics` dependency.

Fixed:
- glTF: the node chain had lost the real-world placement (it was only in the metadata). The site node now moves back by the anchor in 64-bit numbers; vertices and lower nodes stay small. The anchor is in `asset.extras.origin` (the docs said scene extras). Law updated.
- `shows` compared building-local extents with the world section box, so selection and editing could drop elements of a building that is moved or rotated. It now places the extent first. Law `the_section_box_meets_an_element_where_its_building_stands`.

Still open: glTF importers that keep node transforms in 32 bits snap the whole model (not its parts) to their grid; two windows with different looks re-serialise each other's meshes during uncommitted renders.

## Row 18: sun path and shadows (second round)

**Not compiled.** The edited `.rs` files parse (`rustfmt`). The oracles pass (`--check`): the new one, the world look and light one, and the sun crate's.

`A` = BIM `🪆️subsets/✳️any`.

| Area | Where |
| --- | --- |
| Settings, the one field rule, path dome, shadows, plan diagram (shared by editor and viewer) | new `A/🖌️render/☀️sun` (module of the `tests-5` crate, about 20 KB) |
| Cast triangles without union | `Casting::mesh_faces` in `A/🧬️schema/💡️inferences/☀️sun/🌑️shadows` (`add_mesh` uses it) |
| 3D, editor | overlay of the world window: shadows, month, hour and day curves, sun, cardinal and sun markers; settings `sunPath`, `sunShadows` (4 schema mirrors) |
| 3D, viewer | sun study in the window config, verb `setSun` (chrome group and palette), the sun as light |
| Plan, editor | diagram (stereographic) and shadows under the linework; six sun settings in the plan config (4 schema mirrors) |
| Commands and chrome | `setView` `sun_*` on plan and world windows, sun measure group in both; labels English and German |

Laws: `A/🖌️render/☀️sun/🧪️tests` (fixtures, `🐍️.py`, `🔬️unit`): shadow tips, sun on the dome and in the plan, diagram bounds, field rules. No solar library is installed, so the oracle is my own Python of the Astronomical Almanac formulae (not the crate's NOAA equations) plus NOAA refraction. Updated: viewer command and chrome tests, window config tests, world scene test.

Partial or not done:
- Shadows fall on one flat plane (lowest ground storey floor): none on terrain, roofs or walls; terrain, pads and stand-ins cast none. Terrain above that plane can hide them.
- Shadows are opaque flat triangles (overlaps do not darken); the union of the sun crate is not used because its crossing search is too slow for a whole building in one render.
- The viewer's plan window has no diagram. `setSun` needs field and value, so the keyboard path is the palette or the focused chrome control.
- In the editor a sun change rebuilds the energy and structural overlays of that window too (one cache).
- `render::world::WorldView` has two new fields (`sun`, `ground`).

No new crates, dependencies or changes needed in other lanes. Files touched outside row 18's list: the plan window and its config, `✏️editor/{🎛️chrome, 🎮️commands/🪟️set-view, 🗣️terminology}`. `I/🗺️plan-linework` is unchanged (the diagram depends on window state, so it lives in `render`).

## Row 18, second reader (2026-12-24)

Read only, nothing compiled or run (`rustfmt --check` of `render/☀️sun` shows its parse state). Azimuth, true north, building rotation and anchor agree between sun path, shadows and light; shadows point away from the sun; no shadows below 1° and no light or sun marker below the horizon; off by default and cheap when off; crate dependencies, the `setSun` route and EN/DE labels hold.

Fixed: the plan wrote one canvas record per shadow triangle; records now carry 128 faces each as rings (same winding, nonzero fill).

Still open: shadow faces are recomputed on every plan render while the study is on (also before the kept layer is compared) and have no progress or cancel; linear in triangles.

### Plan shadow cache (the open item above, not compiled)

`ShadowCache` (sun crate, `🌑️shadows`) is kept by `GestureOwner`: faces per element and sun (moment, place, true north, ground), recast only when a solid's fingerprint or the sun changes, 4 suns. A plan render casts at most 20,000 triangles and notes "Shadows: N of M"; the rest is cast by the `analyseModel` job (claimed through `pending_effects`, progress EN/DE, cancellable, full redraw). Law: `shadow_faces_are_reused_until_what_they_depend_on_changes_and_arrive_in_slices`.

For the coordinator: new dependency `semio-s-artifact-bim-model-sun` in the gestures `Cargo.toml` (edited; lock file not).

Limits: element fingerprints are still hashed on each layer rebuild; the 3D shadows are not cached; the viewer has no plan diagram.

## Carry-over of `section-box-ccx-1224.patch` (2026-12-24, not compiled)

The patch was not applied. ccy's rebased design already stores what ccx would; no second conversion was added. Compared by reading:

| Path | ccx | ccy |
| --- | --- | --- |
| Pointer ray hit | `to_plan(hit)` | `grounded`: hit plus anchor, then `to_local` (all three world pointer commands, the only source of a ground point) |
| Working plane | `to_world(..)[2]` | storey `absolute_elevation` (same number; the anchor is plan only) |
| Preview marks | `to_world` | `to_world`, then minus the anchor |
| Column height drag | camera through `to_plan` | stored camera (model coordinates, `setCamera` adds the anchor) through `to_local`, height minus datum |
| Picking | instance ids | instance ids |
| Section box | element extent placed | the same (`shows`, fixed in the second reading) |

No behaviour gap. Changes: `world::working_plane` extracted (so a law can read it) and `gestures::eye_of` made `pub`.

Laws brought over to `✏️editor/🧵️gestures/🧪️tests/🔬️unit`: `a_column_dragged_in_3d_in_a_placed_building_stores_what_it_stores_unplaced_and_returns`, `drawing_in_3d_in_a_placed_building_stores_the_unplaced_coordinates_and_marks_them_where_the_ray_hits` (also the preview marks; replaces ccx's two drawing and preview laws). Fixture `🧪️tests/🧫️fixtures/🏗️placed-building`: ccx's numpy cases plus an `anchor` per case and a `georeferenced` case (the placed case shifted by (2600000, 1200000), not numpy-generated). All three cases agree with a stdlib Python recomputation to 5e-10 (numpy is not installed for the system `python3`). No section box law added: `the_section_box_meets_an_element_where_its_building_stands` exists.

Tree reveal patches (`tree-reveal-ccx`, `tree-reveal-review-ccx`): both reverse-apply cleanly as a dry run, no `.rej` or conflict markers in their files, no duplicate keys in their `Cargo.toml`s; play app and outliner carry `revealing` and the new `views_row` argument; no lane file builds a `TreeWindow` literal. Read only.
