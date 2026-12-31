# Audit: cooling video (staffage, detail level, composition, sun shading)

Clips under `🎓️teaching/🏛️architecture/⚡️energy/❄️cooling/🎬️clip/`: `⚖️heating-comparison` (3 beats), `👥️internal-gains` (5), `💧️transmission-humidity` (2), `☀️solar-radiation` (2), `📐️system-sizing` (2), `🌤️summer-strategy` (3); `🗺️roadmap` is a title card. 17 beats. Checklist from PLAN.md section 3: (a) staffage scale, (b) construction fidelity, (c) staffage density, (d) composition. Every beat was rendered as a full `-ql` video before the changes and reviewed as contact sheets (before/after pairs in `~/Desktop/semio-screenshots/cooling/`). Changed beats were rendered again.

Status: fixed = changed and verified in frames, open = noted with a concrete fix, n/a = chart, flow chart or schematic by design.

## Sun shading (priority)

Every shading drawing now goes through one shared helper, `window_blind(window, metre)` in the visuals module: head box (140 mm) on the lintel, blind falls in front of the opening to 30 mm below the sill, its axis keeps 40 mm clear of the outer drip sill, lamellae 80 mm on 70 mm pitch at the house/room metre. Before, the three clips called `raffstore_glyph` without `metre`, so the blind was scaled to `window height / 1.5 m` and hung at an arbitrary `outer - 0.35 * depth`, with the chip, labels and crosses on top of it.

| Clip | Beat | Defect | Fix | Status |
| --- | --- | --- | --- | --- |
| heating-comparison | 3 Kühlsystem | Blind stretched to window height (a, b); the `Außenliegender Sonnenschutz` chip sat on the AHU and the blind was hidden behind it; the chip under the floor hit the caption. | `window_blind(win, room_metre(house["storey_height"]))`; two-line callout chips with leaders (shading upper left to the blind head, thermal mass upper right to the slab end). | fixed |
| summer-strategy | 1 Last zuerst senken | Blind stretched; small red cross centred on each window covered the blind (b, d). | `_blinds` uses `window_blind` at the house metre; crosses doubled in size and moved into the outflow lane in front of the blind. | fixed |
| solar-radiation | 5 Solare Kühllast | Blind built from `ROOM_CLEAR_M` offsets, ignoring the lintel; label `Raffstore` floated under the floor without a link (a, d). | `window_blind(room["windows"][0], metre)` with `metre = room_metre(room["h"])`; label with a vertical leader to the rail; sun raised so no ray crosses the blind. | fixed |
| internal-gains | 4/5 | No blinds drawn (chips only), test keeps it that way. | None. | n/a |

Test: `WindowBlindTest` in `🏗️authoring/🎨️visuals/🧪️tests/🐍️.py` with case `windowBlind` in `🔣️.cases.json` (house storeys 0.96 / 1.2 / 1.56 u): chord 0.08 m and pitch 0.07 m at the metre, convex-hull height (scipy `ConvexHull`, third-party cross-check) equals lintel + 0.14 m head and sill - 0.03 m, blind right edge left of the drip sill by the stand-off, height is the window plus head plus rail drop (not a stretch). Each clip adds its own geometry test (see Checks).

## Beat table

| Clip | Beat | Defect | Fix | Status |
| --- | --- | --- | --- | --- |
| heating-comparison | 1 Winter | House 3.6 x 3.6 u in the middle of the canvas with a 0.8 u gap on all sides, empty rooms with only the 5 sources placed by absolute coordinates at scale 1; watt cards touched the right eave; `Interne Gewinne` under the floor ran into the caption (c, d). | House scale 1.2 (4.3 x 4.5 u) at (1.4, -0.92), all sources placed relative to the house centre; cards right of the eave; tag on the floor level left of the house. | fixed |
| heating-comparison | 2 Sommer | Same small house. | Same shared `_house()` change; thermometer moved to x 5.35. | fixed |
| heating-comparison | 3 Kühlsystem | House empty, AHU stack and labels tiny in the left third, chips on top of the AHU (c, d). | Same house; the occupants and the kitchen/desk/lamps stand in the house in every beat; AHU paths and labels scaled with the house (`k = HOUSE_SCALE`); lever callouts with leaders. The AHU itself stays 0.66 m tall (true metre), so it is still small. | fixed (AHU size open) |
| internal-gains | 1 Büroraum | Room 6.6 x 2.5 u with two desks and no one in them; the workstation chair poked 0.12 u into the left wall (a, c, d). | Room 8.4 x 3.1 u; workstation moved clear of the wall (`OFFICE_STATION_INSET_M`); seated worker at the second desk and a standing colleague; all at the room metre; heat points follow the new figures. | fixed |
| internal-gains | 2 Menschliche Wärme | Room and activity row use `real_room_section` and one worker; activity row centred (x mean -0.55). | None needed. | n/a |
| internal-gains | 3 Geräte und Beleuchtung | Room shrinks to 0.78 under formula panel and caption; desk and server only; cable run on the floor blocks floor furniture (c). | None. Fix: lift the cable to a wall strip, add a seated worker at the desk. | open |
| internal-gains | 4 Summe | Three icon cards, formula rows: schematic. | None. | n/a |
| internal-gains | 5 Minderung | Chips and cards: schematic. | None. | n/a |
| transmission-humidity | 1 Opake Bauteile | House empty; `U` token inside the house at slab height. | `furnish_house(..., HOUSE_OCCUPANTS_SUMMER)` (seated worker downstairs, reader upstairs against the sunlit wall); `U` token moved up to the roof corner so it clears the reader's head. House stays at scale 1.0 (formula panel limits it). | fixed |
| transmission-humidity | 3 Lüftungslast | House at 0.8 in the far left, empty, large hole in the middle (a, c, d). | House scale 1.0, centre -3.1, flow reach 1.2 inside the frame; occupants; droplets follow the facade. Bar stack unchanged. | fixed |
| solar-radiation | 1 Einstrahlung | House 0.78 in the upper left, empty. | None. Fix: scale 1.0, `furnish_house`, shift the 800 W card right; cube and chart own the rest. | open |
| solar-radiation | 5 Solare Kühllast | Letterbox room 11 x 2.7 u, empty; blind problem above (c, d). | Seated worker with desk at the left (`furnish`, true metre, typing at rate 0.5); sun raised; blind and label per the shading section. Room width kept for the readouts. | fixed |
| system-sizing | 2 Volumenstrom | Room section shrunk to 5 x 1.7 u in the upper left under the formula stack, ceiling diffuser only (c, d). | None. Fix: add `furnish` worker + bookshelf at the room metre and enlarge the room by 1.3 before the formula stack appears. | open |
| system-sizing | 3 Luftstrom | Balance and formulas: schematic. | None. | n/a |
| summer-strategy | 1 Last zuerst senken | Tiny house (2.9 u wide) in the left third of an empty canvas, a small red cross on each window, one standing person only (a, c, d). | House scale 1.1 (4.0 x 4.4 u) at (-3.8, -1.05) in the free band; worker at desk, reader and the fanning person at the house metre (`HOUSE_OCCUPANTS_SUMMER`, warm environment casts); step list and load bar shifted right; crosses larger and in front of the blinds; flow lanes scaled with the house. | fixed |
| summer-strategy | 2 Sorptionskühlung | Plant schematic fills the left 70 %; heading box collides with the DIN reference; `Sorptionsrad`/`Plattenwärmetauscher` labels touch; `Solarkollektor` tag near the caption (d). | None. Fix: shift the plant by 0.8 u right, shorten the heading, stagger the two labels. | open |
| summer-strategy | 3 Komfortstrategie | Decision flow chart, no scene. | None. | n/a |

## New shared pieces

* `window_blind(window, metre)` plus `RAFFSTORE_STANDOFF_M`, `RAFFSTORE_RAIL_DROP_M` in the visuals module.
* `HOUSE_OCCUPANTS_SUMMER` and the `occupants=` parameter of `furnish_house` (worker and reader in the `indoor-warm-summer` environment).
* Clip helpers: `_gain_tag`, `_callout` (heating-comparison), `HOUSE_SCALE`/`HOUSE_CENTER` constants in heating-comparison and summer-strategy, `HOUSE_SCALE_B3` and the `section`/`occupants` keys of `_build_house` (transmission-humidity), `OFFICE_*` constants (internal-gains).
* No new casts. I added `cooling-furnishing-*` casts first and removed them again because no cooling scene needs furniture beyond the existing warm casts (`course_staffage` flags unused casts).

## Checks

* New language-agnostic cases and python tests: visuals `WindowBlindTest`; heating-comparison `composition` (house size inside the safe band, person 1.5-1.9 m, pieces inside the walls, blind geometry, callouts and thermometer inside the frame); summer-strategy `overview` and `blinds`; solar-radiation `raffstore` (blind and worker); internal-gains `office`; transmission-humidity `houses`. Source-string needles of the old stretched-blind calls were replaced.
* Passing: heating-comparison 6, summer-strategy 6, solar-radiation 8, internal-gains 9, transmission-humidity 4, system-sizing 4; visuals `🐍️` 31, `scenes`, `sections`, `section_consumers`, `course_staffage`, `labels`, `transforms`, `icons`. The staffage_only rule for solar-radiation (it now uses staffage) was declared in its json.
* Not mine, not touched: cooling `🧪️tests/🐍️` (4 errors, `SEMIO_TEACHING_OUTPUT_ROOT` not set); visuals `integration` (caption fits of Beat3_LatenteLast, Beat3_LueftungslastImSommer, Beat5_SolarCoolingLoad, Beat3_IsolateAirflow, summer-strategy B1-B3 in both languages, physics constructor bounds); visuals `staffage_only` (system-losses mirror, internal-gains Beat3 `.flip(UP)` yaw, heat-flow `unit_block`, conduction `_lattice` and Beat6); `media_staffage` (checkpoint cache errors).
* Posters under `🖼️posters/` were not regenerated (needs the `repo` render tool). Morph transition ids, narration keys, `hold_for` and timings are untouched; `LAYOUT_CHECK=1` was not run (frames were reviewed as contact sheets at 854 x 480).
