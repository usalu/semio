# Full pass: physics fundamentals (8 beats)

Clip: `🎓️teaching/🏛️architecture/⚡️energy/🧲️physics/🎬️clip/🧲️fundamentals/🐍️.py`. Baseline of every beat rendered with `LAYOUT_CHECK=1` and looked at before the first change. "Caption has N lines" from the checker is a false positive of captions with formula symbols (they are drawn on two lines).

## Defects found and what was changed

| Beat | Was wrong | Now |
| --- | --- | --- |
| 1 Leistung | First 17 s of the course: only "P in W" on an empty canvas. | Mains line feeds a bulb and a kettle; particle density in the true ratio 1 : 33 (60 W : 2 000 W). The joules delivered in one second are counted live beside each device, then `1 W = 1 J/s`, `P = 60 W`, `P = 2 000 W = 2 kW`. |
| 1 | Nothing named height and width of the area; vacuum cleaner icon cropped; no value in the area; `E = P·t P = E/t` ran together. | Braces "Höhe = Leistung P" and "Breite = Zeit t"; whole devices in a taller frame; "1 kWh" stays in the area while it changes shape; arrow between the two forms. |
| 1 | Scale of powers without any number on the axis; span "x 3·10^11". | Powers of ten stay on the axis; 9 TW / 40 W = 2.25·10^11, shown as x 2·10^11. Month names on one baseline. |
| 2 Energie im Alltag | The spoken line "4 000 kW verbraucht" vanished while its frame widened. | Words stay on top. |
| 2 | "1 kW over 1 h" was 13 s of standing picture beside an empty half. | Power-time area grows from 0 to 1 kWh beside the house, then the formula, then each unit pulses with its side. |
| 2 | Vacuum cleaner labelled "P = 1 kW" while the caption says 700 W and the clock 86 min. | P = 0.7 kW (0.7 kW · 1.43 h = 1 kWh), larger device, tank on the same floor. |
| 2 | Shower: thermometer column stood at 10 °C while its number ran to 38; cable dots ended in the air; steam crossed the number; clock started at 86 min. | Column, number, litres, tank and clock run together; the cable feeds a drawn instantaneous heater, cold pipe in, hot pipe to the mixer; clock starts at 0. |
| 2 | "30 l" and "38 °C" turned into 30 kg and 28 K without a word, and flashed back later. | "30 l -> 30 kg" and a bracket Δθ = 28 K on the thermometer appear first, then fly into the formula. |
| 2 | Prefix ladder contradicted the caption (caption: Mega = Million; picture: "Tausend · Mega"). | Each row states the base unit: "6 Nullen, Million Wh = 1 MWh, Mega"; the "k" step shows 1 000 kWh = 1 000 · 1 000 Wh = 1 MWh. |
| 2 | Second house empty, air passed closed glass, slab lost its layer lines. | Same occupants as the first house, lower window open, air turns before the desk, slab with layer lines. |
| 3 Energieerhaltung | Internal gain "200 W" beside a 60 W lamp and two people. | Both people labelled 100 W; 60 + 100 + 100 = 260 W; heating 940 W, cooling load 760 W; solar part labelled 500 W. |
| 3 | Light ray through the worker, one ray out of the window; standing person pressed to the chair; formula 0.15 u under the slab; "Reflexion" on the wall; unit kWh beside joule bars; law clause 24 s. | Rays end on wall, floor and chair; air between the people; room higher; label clear; E_ein, E_aus and ΔE_Speicher stand on the picture before the formula, unit J; law clause 15 s. |
| 4 Wärmepumpe | The machine stood still during more than half of every clause; radiator floated in front view; no house. | Refrigerant, air and heating water run through all clauses without a jump; real layered room, pipes pass the wall in sleeves, radiator in side view on the wall with feed and return; "kalte Außenluft" and "warmes Haus" arrows in the first clause. |
| 4 | Final-energy house empty with a front-view radiator; no tank and no meter. | Furnished house, boiler, pipes, radiators in side view under both windows, fuel tank and electricity meter at the arrows. |
| 4 | Stacked labels touched; names of the bar chart on different baselines. | More line spacing, one baseline. |
| 5 Strahlung | Formula panel on the floor slab. | Panel at its normal place, 0.4 u clear. |
| 5 | Winter: room at 35 °C with the heating at 625 W. | Room back at 20 °C, heating 1 000 - 576 = 424 W. |
| 5 | Whole slab turned orange; "langwellig" outside the room, "kurzwellig" far from the rays; rays over the sun and its label; blind own construction; bars starting at 15 °C. | Thin warm surface layer; labels at their rays; shorter shaded rays; shared `window_blind` that lowers; two thermometers. |
| 5 | Magnifier cramped, long wave almost flat. | Rows spread, both waves with the same height. |
| 6 Thermische Masse | First clause: motionless block. | Heat flows in, then m, c and Δθ appear with their names and later colours. |
| 6 | 2.67 kWh / 0.7 kW shown as 3.9 h; no temperatures on the axis; norm tag on the slab; window closed at night; purge air through the worker. | 3.8 h; 16, 24, 32 °C; tag clear and gone before summer; window tilts open and closes; air turns before the desk; air and radiation keep moving. |
| 7 Sensibel, latent | Flows stopped after a few seconds; vapour dots stayed behind when the pot had gone; "26 °C · φ" read as a product; the thermometer stood far from the pot; duct drawn as two loose lines; plume through its label; radiator cut; drops in the air. | Boiling, vapour and supply air keep moving; the thermometer stands at the pot and its vapour box fills with the temperature; dots leave with the pot; "26 °C, φ"; duct with a body; plume clear; whole radiator on the wall; condensate collects at the foot of the pane. |
| 8 Zusammenfassung | Text table only. | Each row carries the object of its beat (kettle, meter, lamp, compressor, sun, slab, pot). |
| 2 (last round) | The growing area swept through its own number. | The number runs beside the moving edge. |
| 5 (last round) | "langwellig" and "θ = 20 °C" touched while one replaced the other. | The old label leaves first. |
| 4, 5, 7 (last round) | Radiators in side view were cropped at the foot. | Whole radiator, hung on the wall face. |

## Tests changed

- `🔀️transitions/🔣️.json`: `law.sum-to-heat` and `law.heat-to-room` 4.0 s -> 2.6 s, so the law clause no longer stands still.
- `🧪️tests/🔣️.cases.json`: the hold of the view clause is searched as `hold_for(self, N, "view"`, because it now has moving content (`during=`).
- `🏗️authoring/🎨️visuals/🧪️tests/🐍️integration.py`, `test_physics_scene_constructor_bounds`: expects the radiator in side view hung on the wall. It expected the front view before (author's correction 8).
- `🏗️authoring/🎨️visuals/🧪️tests/🔣️scenes.json`: the clip uses the shared `window_opening`, its own `_open_window` is gone.

## Opening windows

Beat 2 (design clause) and beat 6 (night) use `window_opening`, because `open_window` / `pose_animation` do not move the sash.

## Checker on the final renders

German, preview profile. No reports besides captions, except four false positives, checked on the picture: beat 1 "Start" (the text on its own button), beat 2 "Glas - Strahlung" and beat 4 "Gebäudegrenze" (2), both in the empty corner of the house's bounding box beside the gable.

## Watched

All 8 beats: all sheets (one frame every 2 s) looked at. Beats 2 and 5 got one small change after that; the changed clause was looked at again on a new render. Not checked: English version, 1080p profile.

## Open

- Beat 5: the room still fills only the middle of the width; the sides are used by sun, magnifier, pane and thermometers one after the other.
- `🏗️authoring/🎨️visuals/🧪️tests/🐍️integration.py`: `test_authored_captions_fit_in_both_languages` holds older caption texts (14 sub-tests). No caption was changed in this pass.
- Posters not renewed.
