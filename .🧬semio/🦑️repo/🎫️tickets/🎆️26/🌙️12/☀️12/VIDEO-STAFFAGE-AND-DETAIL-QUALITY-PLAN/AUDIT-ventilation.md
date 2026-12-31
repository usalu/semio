# Audit: ventilation video (staffage, detail level, composition)

Clips under `🎓️teaching/🏛️architecture/⚡️energy/🌬️ventilation/🎬️clip/`: `❓️need`, `📦️volume`, `🌡️heat-flow`, `🪟️natural`, `⚙️mechanical`, `🤝️handoff` (18 beats; `🗺️roadmap` is a title card). Checklist from PLAN.md section 3: (a) staffage scale, (b) construction fidelity, (c) staffage density, (d) composition. Every beat was rendered as a full low-quality video before the changes and key frames were reviewed; the fixed beats were rendered again (single frames at `-qm`, full beat at `-ql` with `LAYOUT_CHECK=1`).

Status: fixed = changed and verified in frames, open = noted with a concrete fix, n/a = schematic or chart by design.

## New shared pieces (visuals module `🏗️authoring/🎨️visuals/🐍️.py`)

* `outline_metre(height)`, `outline_floor_y(center_y, height)`: the metre and floor top of a closed room whose outline (slabs included) is `height` high. The two clips that draw `_room(real=True)` used a different metre for their figures (see defect 11 and 10).
* `furnish(cast, metre, floor_y, left=|right=, mirror, rate)`: staffage placed by its drawn bounds, so furniture touches a wall or neighbour exactly. `footprint(piece)` gives the keep-out box.
* `furnish_house(house)`: office worker at a desk downstairs, reader on a chair upstairs, at the house metre, against the right wall.
* New casts in `🧍️staffage/🔣️.json`: `ventilation-furnishing-bookshelf`, `-sofa`, `-table` (catalog assets `bookshelf`, `three-seat-sofa`, `dining-table`, thermal view, 25 K span like every cast of the video).

## Beat table

| Clip | Beat | Defect | Fix | Status |
| --- | --- | --- | --- | --- |
| need | 1 Lüftungsbedarf | Room is a small box in the upper left (4.5 m clear at 0.72 u/m), the lower half of the free band is empty; `Zuluft`/`Abluft` tags sit outside the left wall at the frame edge, which blocks enlarging the room; the counting strip (`4 ×`) starts beyond `SAFE_LEFT` once the room grows (d). Four occupants already at true metre. | Room 0.85 u/m (5.3 m wide), centred in the free band (`room_c` = -3.66, 0.55); tags moved under the wall openings; flow lane starts 0.55 u in front of the walls; chip strip re-spaced inside the room width. Case `need_room` in `🔣️.cases.json` updated. | fixed |
| need | 2 Lüftungsweg | House 1.05 scale, empty (no people, no furniture), windows small in a big canvas (c, d). | House 1.2 scale at (-1.2, -0.45); `furnish_house` adds worker and reader; stream paths rescaled with `f = scale/1.05` and re-routed above the desk (out path) and before the chair (in path). | fixed |
| volume | 1 Innenvolumen | House section at 0.37 u/m is empty and sits in the left third; fill/volume story needs pure air. | None: volume bookkeeping, furniture would blur the net-volume fill. Scale-up to 0.46 collides with the formula panel and the `10 m` dimension (needs a layout slot, see PLAN B5). | open |
| volume | 2 Luftwechselrate | Same empty house for the fill animation; six mini rooms use staffage at the one metre of all mini rooms (`_USE_UNIT`). | None needed for the house; mini rooms are already furnished (crates, MVHR, desk worker, classroom, cook, operating table). | n/a |
| volume | 3 Volumenstrom | The 4-person room's left outer wall at x = -6.92 touches the frame edge (outside `SAFE_LEFT` = -6.8) (a, d). | `room_c` -4.15 to -3.95 so the outer wall is at -6.72; test `test_volume_people_room_stays_inside_the_safe_left_limit`. Occupants already via `room_occupants`. | fixed |
| heat-flow | 1 Luftwärme | 1 m^3 cube and heater icon: schematic. | None. | n/a |
| heat-flow | 2 Sensible Wärme | Small house section (0.85) empty (c). | `_house()` now adds `furnish_house` (worker and reader at the house metre, against the right wall, clear of the window streams that reach 1.05 u from the left wall). | fixed |
| heat-flow | 3 Latente Last | Same empty house. | Same `_house()` change. Caption fit and `unit_block` primitive cube rule were already failing before this work. | fixed |
| heat-flow | 4 Winter und Sommer | Two 0.6-scale houses, empty (c). | Same `_house()` change (persons about 0.5 u tall, true to the house metre). | fixed |
| natural | 1 Fensterregeln | One typing worker in an empty 5.6 m room; inflow path dipped through his desk (c, d). | Sofa and bookshelf from the catalog; worker moved to 3.5 m; inflow path lifted to the window level so it ends before the worker. | fixed |
| natural | 2 Stoß oder Kipp | Two empty 4 m rooms (only radiator and clock) (c). | `_vent_room` adds a sofa at the back wall below the clock; cold-air path ends above the sofa; the `Q = 600 W · 50 %` radiator label became two lines right of the sofa (it ran through it). Persons were deliberately not added: clock, % gauge and the diagonal cold-air paths fill the interior. | fixed (people open) |
| natural | 3 Querlüftung | 8.5 m room completely empty, flow rows through the middle (c). | Sofa, seated reader and office worker (`CROSS_LIVING`); flow rows lifted to 1.5/1.8/2.1 m so they clear the seated heads (1.41 m); room re-anchored (metre 0.76, floor -0.45) so the formula panel keeps its gap. Vertical size is capped by the formula panel, so the room cannot grow further. | fixed |
| natural | 4 Auftrieb | Room at 0.5 u/m with a single person, no furniture; the stack formulas below cap the scale (c). | Bookshelf at the right wall, clear of the inlet to shaft path. Scale cannot grow (later stage adds the 4.4 m shaft). | fixed |
| natural | 5 Nachtlüftung | Icon room for the thermal mass fill and the sun/raffstore: empty. Raffstore is built with `raffstore_glyph(..., metre=metre)`, windows span the wall (b OK). | None: the fill colour is the message; staffage would hide it. | n/a |
| natural | 6 Grenzen der freien Lüftung | Person scaled with the wrong metre: `_stand` assumed a 2.5 m clear room of height - 0.16, but `_room(real=True)` has slabs, so the person was 19 % too large and 0.1 u below the floor (a). Summer badge collided with the `Abluft` tag; no furniture (c, d). | `_stand(..., real=True)` uses `outline_metre`/`outline_floor_y`; sofa in the lower right under the flow diagonal; badge moved to the right column; room shifted right by 0.3 u so the `Wandventil` tag is no longer outside `SAFE_LEFT` (`LAYOUT_CHECK` reported it off-frame). Vent and shaft detail untouched (already done). | fixed |
| mechanical | 1 Grundtypen | Same wrong-metre person in all three rooms (18 % too large, feet in the slab), rooms bare (a, c). | `_stand(..., real=True)`; `_furnish_room` adds a pendant lamp under the ceiling and a low table, both clear of the low-supply-to-high-extract diagonal. | fixed |
| mechanical | 2 Wärmerückgewinnung | Plate exchanger schematic small in the upper half; lower third empty (d). | None: scheme by design. Fix note: scale the exchanger block by 1.3 and re-anchor the efficiency bar to the free band. | open |
| mechanical | 3 Anlagenvergleich | Three small rooms with one person each; the cast scale is set per room by `height` so no cropping. | None now. Fix note: reuse `_furnish_room` with a smaller table or a lamp in each panel. | open |
| mechanical | 4 Kanalquerschnitt | Duct and circles: schematic; tube runs off the left edge by design. | None. | n/a |
| handoff | 1 Zusammenfassung | Cards and chain of chips: no scene. | None. | n/a |
| handoff | 2 Übergabe Heizung/Kühlung | House 0.8 scale empty (c). | `furnish_house`; circuit path lifted at the upper right so it passes above the reader. | fixed |

## Checks run

* Language-agnostic cases in `🧪️architecture/🔣️.cases.json` (`outline`, `furnishing`, `crossRoom`, `volumeRoom`, `lifeLikeBeats`, updated `need_room`) with the python tests `VentilationStaffage` and two new tests in `VentilationArchitecture`; shared helpers are covered by `FurnishingTest` in `🏗️authoring/🎨️visuals/🧪️tests/🐍️.py` (cases `furnishing`). Catalog sizes (`heightM`, `widthM`) are read from the catalog JSON as an independent oracle; the drawn bounds are measured with numpy over the Manim points.
* `LAYOUT_CHECK=1` on all changed beats: only the known caption-fragment counts (math inside captions) and the `+` of the Aeff formula panel were reported; no collision with the new staffage.
* Failures that were present before this work and are not touched: ventilation `🐍️transitions.py` (4: `become` site in natural, `guides-thin` 1.3 s vs 1.5 s, two `aeff` transition kinds), `🐍️numbers.py` (1: `0.069` in Auftrieb narration), visuals `integration` (caption fit of cooling and heat-flow Beat3, physics radiator height), `staffage_only` (heat-flow `unit_block`, heating `_lattice`, demand mirror), missing `jsonschema`/`SEMIO_TEACHING_OUTPUT_ROOT` for the staffage schema and volume tests.
* Posters of the Ventilation chapters (`🖼️posters/`) were not regenerated here (needs the `repo` render tool).
