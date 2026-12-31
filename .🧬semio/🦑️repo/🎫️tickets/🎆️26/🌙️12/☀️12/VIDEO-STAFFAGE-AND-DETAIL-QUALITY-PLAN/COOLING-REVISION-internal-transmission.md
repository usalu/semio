# Cooling revision: internal gains and transmission/humidity

Clips: `🎓️teaching/🏛️architecture/⚡️energy/❄️cooling/🎬️clip/👥️internal-gains/🐍️.py` (Beat1 to Beat5) and `…/💧️transmission-humidity/🐍️.py` (Beat1, Beat3). Baseline = 6 fps `-ql` renders, reviewed as contact sheets, then iterated until clean. Screenshots: `~/Desktop/semio-screenshots/cooling-revision/internal-transmission/` (`before_*`, `after_*`). Scratch renders: `/private/tmp/claude-501/-Users-niloufarghandehariyoon-Developer-semio/eabf3530-a6e9-4cf3-93ec-2a46b206f55e/scratchpad/coolB/`.

Vocabulary used: catalog casts of the warm summer environment (seated worker, standing adult, desk and chair, server rack, pendant lamp, laptop, sleeper, walker, jogger, fanning person), one new cast `cooling-internal-gains-bookshelf` (bookshelf in `indoor-warm-summer`; the existing one is `office-neutral`), `real_room_section` (real wall and slab thicknesses, layer lines, full-thickness window glyph), `house_section` + `furnish_house` (summer occupants), `window_opening`, `thermometer_glyph`, `math_readout`, `watt_anchor`, `dim_arrow`, theme colours only. No hatching, no fibre lines (insulation is cut material with air pockets), no trees, no blinds, no plan casts (the clip is declared vertical).

Shared helpers: none added or changed in the visuals module. Local helpers: `_office`, `_office_people`, `_worker`, `_station`, `_standing`, `_pendant`, `_shelf`, `_balance`, `_bar_total`, `_tag`, `_block`, `_ground`, `_sun`, `_layer_callouts`, `_cables`, `_polyline`, `_usage_slots` (internal gains); `_house_at_ground`, `_wall_strip`, `_profile_line`, `_heat_arrows`, `_psychrometric`, `_psy`, `saturation_kpa`, `humidity_ratio`, `dew_point`, `wall_u`, `wall_profile` (transmission-humidity).

Morph ids, narration keys and clause order are unchanged (`cooling.internal-gains.room.facade-to-shell`, `…activity.figures-to-dots`, `…hall.single-to-first-icon`, `…hall.first-icon-to-grid`, the four `cooling.transmission-humidity.formula.*`). Beat durations moved by under 2.1 s (35.5 to 35.8, 89.3 to 89.7, 78.2 to 76.2, 69.3 to 69.0, 40.3 to 40.2, 60.5 to 60.3, 69.0 to 68.8); every clause now books the time its plays use (`hold_for(used=…)`), where the old Beat 3 let the clause run long.

## internal-gains

| Beat | What was weak | What was done |
| --- | --- | --- |
| 1 Büroraum | House 3.6 u alone in the middle of a black canvas, no ground, a sparse 8.4 u office (desk, two people, nothing explained), floating labels. | Street scene at one metre (0.42 u/m): residential house (worker and reader) and a three-storey office bay with people on every floor, ground band, sun with corona, passer-by, `Wohnbau` / `Nichtwohnbau` tags and a leader for `Büros · Gewerbe · Schulen`. The zoom is a real scale-up of the middle storey (others fade first), then the layers of the right wall are named with their thickness (Innenputz 1,4 / Mauerwerk 17 / Dämmung 15 / Außenputz 2,2 cm = 36 cm) before the existing morph into the room shell. Room: mirrored worker at the window, lamp, second worker, standing colleague, bookshelf. Outro: leader tags (Personen, Geräte, Licht), ripples, live indoor thermometer 24 to 29 °C (without cooling) and the per-workplace card 120 / 60 / 40 W. |
| 2 Menschliche Wärme | Room left-aligned and empty, tags floating, readout card colliding with its bar, persons overlapping the scale line, heavy tier bars. | Room with worker and shelf lower in the band; three leader tags (Strahlung, Konvektion, Atmung); right column grows a 120 W bar split 80 W sensible and 40 W latent with live values and a total span; watt card above it. Activity row on a floor line with live W readouts (bigger figures), people for `n` moved off the scale labels and sized to it, thinner stalls in the hall. |
| 3 Geräte und Beleuchtung | Room shrank to 0.78 under the formula, a floor cable run, tiny dash laptops, no numbers. | One fixed room (no shrink). Workstation (desk and chair), seated worker with notebook, rack; supply cable runs inside the screed between the real layer lines from a distribution box on the wall and rises beside each device (floor stays free). Live stacked `P_el` bar 60 / 100 / 300 W, `Σ P_el` readout, then the `Q̇_i,e` bar grows to 322 W while `f_N` counts to 0,7. Usage cards: ten laptops or ten racks per room, opening one by one, live `f_N = 0,7 ⇒ 420 W` / `1,0 ⇒ 600 W` / `0,3 ⇒ 180 W`. Lights: worker, shelf, standing person, both lamps radiate (kept), floor light patches, `P_light` bar 40 + 40 W, `f_g` counts to 0,5 while the second lamp dims and `Q̇_i,l` drops to 40 W. |
| 4 Summe | Three icon cards and bare formula rows. | Two floors of the office at one metre with ten workplaces (workers, lamps), `2 × 5 = 10 Arbeitsplätze` span, stacked bar that grows with the ripples of each source (1200 / 420 / 400 W, live total 2020 W), formula morph rows kept, tokens beside the bar, lever chips as wrapped chips in the free gap. |
| 5 Minderung | Sliders only changed colours; no number moved. | Same office as Beat 3; the `Q̇_i` bar follows the sliders live (devices to 40 %, light to 30 %), ghost outline of 2020 W, total 1488 W and `ΔQ̇_C = −532 W`; slider panel widened so no label touches its border. |

## transmission-humidity

| Beat | What was weak | What was done |
| --- | --- | --- |
| 1 Opake Bauteile | Small house in an empty canvas, `U` token at the roof, no numbers, windows and walls unexplained. | House at 1.05 on a ground strip, sun with corona, rays. Left card per clause: `θ_s = θ_e + α·I/h_e` with two thermometers (32 °C air, roof counting to 60,8 °C); `U` clause: the example wall in section (plaster, masonry, insulation as air pockets, render) with its temperature profile, arrows weighted by q, live `U`, `q = U·Δθ_eq` and insulation thickness; adding insulation drives `U` from 0,24 to 0,16; `A` clause: roof 89 m² and wall 209 m² bars, `ΣU·A = 68 W/K`; `Δθ_eq` clause: temperature scale 26 / 32 / 36 °C with `Δθ = 6 K`, `Δθ_eq = 10 K` and `Q̇_T = 68 W/K · 10 K = 680 W`. Morph tokens kept. |
| 3 Lüftungslast | House at 0.8 far left, hole in the middle, sash that never moved, bars with no psychrometry. | House 1.1 on a ground strip, closed sash swapped for `window_opening` (no `open_window`), summer air tracks through the outer leaf; psychrometric chart x in g/kg vs θ in °C with saturation curve: room 26 °C / 50 % (10,5 g/kg), outdoor 32 °C / 50 % (15,0 g/kg); red sensible step 6 K, cyan latent step 4,5 g/kg, dew point 20,3 °C and the heat-exchanger state 27,2 °C (above the dew point, so recovery stays sensible); load bar and readouts follow the narration, chart hides while the sum annotations show. |

## Data checks (python)

Internal gains: 1200 + 420 + 400 = 2020 W (numpy), 80 + 40 = 120 W and the two thirds, `(60 + 100 + 300) · 0,7 = 322 W`, `2 · 40 · 0,5 = 40 W`, mitigation `1200 + 168 + 120 = 1488 W`, saved 532 W, usage cards 420 / 600 / 180 W, bar heights proportional to watts and stacked without gaps, wall layers add to 36 cm, block storeys share slabs at the house metre.

Transmission-humidity: Magnus saturation pressure against the Buck equation, dew point against a scipy `brentq` inversion (20,3 °C), `x_e − x_i = 4,5 g/kg` at 50 % r.h. both, `Q̇_V,sens = 448,8 W`, `Q̇_V,lat = 808,5 W`, UA 67,96 ≈ 68 W/K, wall U 0,24 from the layers (insulation 12,6 cm), profile layers carry one flux (Kirchhoff) with more than 80 % of the drop in the insulation, roof 60,8 °C.

## Tests

`👥️internal-gains/🧪️tests` (`🐍️.py` + `🔣️.cases.json`) and `💧️transmission-humidity/🧪️tests`: cast use, numbers, geometry, cable keep-out, wall card inside the frame for both insulation thicknesses, plus a text-collision test per beat that runs the scene dry through the shared layout guard after every play. Results: internal-gains 18 tests green (the dry-run collision test takes about 11 minutes for the five beats), transmission-humidity 16 green. Shared visuals: `course_staffage`, `sections`, `section_consumers`, `labels` green; `staffage_only` has no entry left for these two clips (mirror calls declared for the seated worker and the standing adult, the wall strip allowlisted as a build-up section); `integration` seated-occupant test moved to `_worker`. Pre-existing failures, not touched: `integration` caption fits (`Beat3_LatenteLast`, `Beat3_LueftungslastImSommer` with its unchanged narration, `Beat5_SolarCoolingLoad`, `Beat3_IsolateAirflow`, summer-strategy beats) and the physics constructor bounds; `staffage_only` for solar-radiation `stairs`, heat-flow `unit_block`, heating internal-gains plan casts and the heating/demand entries; cooling `🧪️tests/🐍️` (`SEMIO_TEACHING_OUTPUT_ROOT` not set); morph tests need `jsonschema`.

## Text collisions (per beat, LAYOUT_CHECK=1 and the collision test)

| Beat | Found and fixed | Remaining |
| --- | --- | --- |
| internal-gains 1 | Use tag against the block wall, work-area label on the lamp cord. | none |
| internal-gains 2 | none after the layout moves (readouts, tags, persons off the scale labels). | none |
| internal-gains 3 | Notebook and rack tags overlapped, `f_N` / `f_g` readout on the sum label, tag on the ceiling slab. | none |
| internal-gains 4 | Lever chips off the frame and in the formula zone, token under the total label, numbers touching the formula box. | none |
| internal-gains 5 | Slider labels on the panel border, thin-segment values overlapping, total inside the ghost outline. | none |
| transmission-humidity 1 | Roof tag under the sun rays, `U` and `A` tokens on roof and slab, left cards overlapping while fading. | none |
| transmission-humidity 3 | Chart title on the ground line, dew-point label on the axis and the curve, sum annotations over the chart, `φ` label touching the bar. | none |

The shared checker reports `caption has N lines` for every caption that carries typeset math (known false positive, also in the heating clips); those lines are ignored. At the time of the last run no bounding-box false positives from house or staffage boxes remain after moving the tokens.

## Open points

* The `facade-to-shell` morph now runs shell to identical shell (the zoom does the visual work); the id and timing are kept.
* The activity row fade (`figures-to-dots`) shows soft translucent blobs mid-morph as before.
* Final 1080p line weights of the new thin layer lines and air pockets were not re-checked; frames reviewed at 854 x 480 and 1280 x 720 stills.
* Posters (`🖼️posters/`) not regenerated (needs the `repo` render tool).
