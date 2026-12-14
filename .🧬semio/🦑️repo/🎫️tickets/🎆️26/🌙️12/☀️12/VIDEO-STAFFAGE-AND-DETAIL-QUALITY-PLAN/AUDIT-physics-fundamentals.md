# Audit: physics fundamentals video (staffage, detail level, composition)

Clip: `🎓️teaching/🏛️architecture/⚡️energy/🧲️physics/🎬️clip/🧲️fundamentals/🐍️.py` (8 beats). Checklist from PLAN.md section 3: (a) staffage scale, (b) construction fidelity, (c) staffage density, (d) composition. Frames reviewed from full low-quality renders of every beat before and after the fixes; `LAYOUT_CHECK=1` run on beats 1-7 after the fixes.

Status: fixed = changed and verified in frames, open = noted with a concrete fix.

| Beat | Defect | Fix | Status |
| --- | --- | --- | --- |
| 1 Leistung | Charts only; device icons (kettle, shower, vacuum) are fitted icons, not scene staffage. No room or wall. | None needed: no building or people in this beat. Icons already use `fitted_staffage`. | n/a |
| 2 Energie im Alltag, house section (meter, person, 4000 kWh) | House section empty: no occupants, no furnishing (c). Person outside is at true house scale already (locked by existing test). | `_furnish_house(house, span=78)`: a seated office worker at a desk on the ground floor and a seated reader upstairs, at the house metre (`room_metre(storey_height)`), right-hand side so the left-wall windows and the sun beam stay clear. Both are the span-78 variants so the scene keeps one thermal colour scale. | fixed |
| 2 second house (sun, slab, openings, air loop) | Same empty house, plus flow paths run through the whole interior, so furnishing it would collide with the intake/exhaust curves. | Re-route `intake`/`exhaust` above the desk (floor+0.55 m) and add `_furnish_house` after the paths are settled. | open |
| 2 shower / battery / scale ladders | Fitted staffage icons and bars only. | None. | n/a |
| 3 Energieerhaltung | Room is an empty 5.2 x 2.5 m box with one lamp; the standing person appears late in an empty room (c, d). | `_workstation` (desk, chair, laptop, worker) at the right wall at 1.0 u/m; light ray 3 ends on the desk top instead of the floor. The standing 1.72 m person stays for the "100 W" clause, so the room shows two people and a desk and chair. Radiator under the window skipped: the heat-loss arrow at floor+0.25 m crosses that spot. | fixed |
| 4 Wärmepumpe, heat pump schematic | Abstract component diagram (evaporator, compressor, condenser): schematic by design, no building. | None. | n/a |
| 4 Wärmepumpe, final energy house (Gebäudegrenze) | House section is empty except the radiator and label. | Add `_furnish_house` and move the radiator next to the reader; needs a keep-out for the "Nutzwärme Q_N" label at (1.8, 0.45). | open |
| 4 bar charts (compare) | Bars only. | None. | n/a |
| 5 Strahlung | Empty 4.6 x 2.4 room, no staffage (c). Sun rays and the lit floor patch ended on a bare floor. | `_workstation` at the right wall; beams are traced with the new `_beam_hit` (floor, right wall, top and left face of the desk/worker boxes) and the lit patch steps up the first lit face via `_lit_profile`, so light lands on the staffage, not through it. Emitter ripples and warm plumes use the lit floor span only. | fixed |
| 5 Strahlung, composition | Room occupies only the middle third of the width; large empty bands left and right of the room in the glass/shortwave clauses. | Scale room to w 5.6 and shift `g`, pane, lens and bar x positions; touches many hard-coded coordinates, so deliberately not done in this pass. | open |
| 5 Strahlung, Raffstore (outside/inside) | Blind built by the shared `raffstore_glyph` in true metres (previous ticket); lamella pitch reads thin at room scale but is not cropped. | Check against catalog `external-venetian-blind` in the shading work package B2. | open |
| 6 Thermische Masse, day/lag small room | Small 3.4 x 1.9 m room empty (c). | `_workstation` at 0.76 u/m with span-78 casts (this beat also draws the 78 K vacuum); flux arrows stay above the head. | fixed |
| 6 Thermische Masse, big room (ceiling/view/summer/winter) | Empty 5.6 x 2.4 m room with heavy ceiling (c, d). | `_workstation` at the right wall at 0.96 u/m. Rising-air/purge paths and ceiling flux arrows end before or above it; the view arrow to the floor now lands on the worker's desk; day-flux arrows and ceiling ripples stay left of `station.x0`. | fixed |
| 6 Thermische Masse, slab / 20 m^2 tile sheet | Concrete block and tile grid are 3D schematic objects, no staffage. | None. | n/a |
| 7 Sensibel und latent, "Mensch" | Standing person floats at the left of the baseline-less band. | Added a ground line under the person. | fixed |
| 7 Sensibel und latent, winter condensation | Window drawn alone as a 1.6 u/m detail: a narrow strip with two small wall stubs and labels bigger than the window, no floor, no ceiling, no room; staffage zoom beyond its design scale (a, b, d). | Rebuilt as a real storey section at 1.0 u/m: wall with window (0.9 m sill, `physics-fundamentals-window-section`), floor slab and ceiling slab with real layer lines (`FLOOR_LAYERS`, `ROOF_LAYERS`, `WALL_LAYERS`, no hatching), a panel radiator under the sill, a standing 1.72 m person indoors, vapour sources inside the room; labels re-anchored, theta label kept under the ceiling. Wall moved to x = -3.8 so the left tags stay inside `SAFE_LEFT`. | fixed |
| 7 Sensibel und latent, cooling coil / duct | Duct drawn as two lines with a fitted coil; schematic by design. | None. | n/a |
| 7 psychrometric charts | Charts only. | None. | n/a |
| 8 Zusammenfassung | Formula table and references, no illustration. | None. | n/a |

## Checks run

* Language-agnostic cases in `🧪️tests/🔣️.cases.json` (`rayCases`, `seatedStaffage`, `lifeLikeBeats`, `detailZoom`) with the python test `LivedInSceneTest`: ray hits are cross-checked against a marched numpy ray; staffage extents are cross-checked against manim bounding boxes of the drawn cast; thermal spans are cross-checked against the staffage manifest.
* `LAYOUT_CHECK=1` on all beats: no new collisions. The reported ones (caption fragment counts, `Endenergie` labels in beat 4, a lambda leader in beat 5, a flow dot near `P_el` in beat 3) were present before and are outside the changed areas.
