# Cooling revision: heating-comparison and summer-strategy

Scope: `🎓️teaching/🏛️architecture/⚡️energy/❄️cooling/🎬️clip/⚖️heating-comparison/` (3 beats) and `.../🌤️summer-strategy/` (3 beats), their tests, and the additive shared helpers they needed.
Scratch renders: `/private/tmp/claude-501/-Users-niloufarghandehariyoon-Developer-semio/eabf3530-a6e9-4cf3-93ec-2a46b206f55e/scratchpad/coolA/` (`base/` = before, `v1`..`v12` = iterations, `render_lc.sh` = render with `LAYOUT_CHECK=1`).
Screenshots (before_* / after_*): `~/Desktop/semio-screenshots/cooling-revision/comparison-summer/`.
The `repo` MCP was not connected, so there is no ticket; this file is the record.

## Shared kit (additive, `🏗️authoring/🎨️visuals/🐍️.py`)

| Helper | What it does |
|---|---|
| `sun_beams`, `sun_beams_pulses`, `sun_beams_stopped` | Parallel sun rays at a real elevation through both windows (outer face), landing on their floor with a glowing floor patch; the stopped variant cuts every ray at the blind axis |
| `blind_lowering`, `lower_blinds` | A `window_blind` unrolls at real size (head box fixed, rail falls, lamellae appear above it); never stretched |
| `sun_corona` | Sun with three-ring corona and 12 ray ticks (the heating solar `_sun`, now shared) |
| `house_ground` | Soil band with layer lines on the grade line; winter adds snow outside the footprint and a roof snow cap |
| `heat_haze` | Wavy heat-haze lines over ground and both roof slopes (scene-time driven) |
| `house_air` | The interior air polygon used for temperature tinting (was duplicated per clip) |

Tests: `🧪️tests/🐍️cooling_kit.py` + `🔣️cooling_kit.json` (12 tests, all green): ray elevation by `arctan2` and landing floor, steeper sun lands closer (ratio = tan ratio), stopped rays end on the blind axis, blind shown-lamella count vs the rail height (numpy), full-blind convex-hull height (scipy `ConvexHull`), ground on the grade line, snow outside the footprint, haze moves and stays near its base, air inside the house, corona geometry.
Casts: no new casts (the exporter needs bun, not available). Removed three casts of this clip that no longer have a source: `shared-desk-winter`, `cooling-heating-comparison-laptop`, `cooling-heating-comparison-laptop-summer` (the seated-worker cast already carries desk and laptop).

## heating-comparison

Common: house moved to y = -0.80 so a 0.2 u soil band fits above the caption; ground section (snow in winter, warm dry soil and heat haze in summer); furniture (sofa, bookshelf, cat in the sun patch in winter) from the start; occupants at true metre (standing person, seated worker with her desk and laptop, reader, toaster on the table, two pendant lamps); sun and beams at real elevations (winter 20 deg reaches 2.5 m deep into the room, summer 38 deg lands near the window wall; ratio asserted = tan 38 / tan 20).

| Beat | Defects found | What was done |
|---|---|---|
| 1 Winter | House alone in an empty canvas, rays unrelated to the sun, watt cards floating, no link to the heating demand the narration talks about | Snow ground and roof cap, park bench and shivering passer-by (catalog), loss tracks through the six envelope parts with lanes; sun with corona, rays and glowing floor patches; annual balance column on the right (Q_l = 16 000 kWh/a frame, solar 3 000 and internal 2 000 stacked from the top, demand Q_h left at the base, blocks shrink to the usable eta = 0.9 values so Q_h = 11 500 meets the lower block exactly); live counting labels; watt cards for person and laptop; closing chip "Auslegungsheizlast ohne Gewinne" with leader to the frame top |
| 2 Sommer | Empty house, thermometer with no limit, heat just a tint | Heat haze over ground and roof, strong summer beams on to hot floor patches with red ripples, transmission inflow tracks, occupants and loads appear in narration order; thermometer 26 -> 35 degC with a green comfort band, dashed 26 degC limit and a live excess readout (Delta = 9 K); envelope outline plus "gedämmte Hülle" tag; U-turn heat tracks at the walls and roof (heat that cannot leave) |
| 3 Kühlsystem | AHU a pole in empty air, blind/chip pile-up, "free" and "latent" steps only a pause, no numbers | Layered plant wall on a slab; unit panel at the top left with live outdoor air 32 -> 18 degC (free ventilation step), supply 32 -> 18 degC, Delta-theta 14 K and the latent row; condensate drops falling from the coil; supply air now runs along the floor, extract air under the roof; Q-dot_C arrow at the ridge; thermometer 35 -> 26 degC with comfort band; shading step: sun and beams, blinds lowering (`lower_blinds`) while the rays are cut at the lamellae and the heat of the blind radiates outward, the slab turns cyan with downward ripples (thermal mass); outro stack to scale T 680 + V 1 260 + S 1 510 + i 2 020 = 5 470 W under the formula with the four sources flashing in turn |

Numbers: Q_l, Q_S, Q_i from the running example (`Q_LOSS_KWH_PER_A` rounded 16 000, 3 000, 2 000, eta 0.9, Q_h 11 500); loads from the same example and the sibling clips (68 W/K · 10 K = 680; 450 + 810 = 1 260; 30 m² · 0.70 · 0.15 · 0.60 · 800 W/m² = 1 512 -> 1 510; 1 200 + 420 + 400 = 2 020), asserted with numpy.

Tests (`🧪️tests/🐍️.py` + `🔣️.cases.json`, 16 green): windows flush on the outer leaf, toaster on the table, beams hit the outer window face, winter/summer reach ratio, house in the free band, person 1.5-1.9 m, pieces inside the walls on their floor and not overlapping, blind lamella/pitch/head/rail at the house metre, balance and load numbers (numpy), column blocks add up to Q_l and the demand meets the lower block, stack segments to scale and contiguous, narration phrases, and the text-collision group (below).

## summer-strategy

| Beat | Defects found | What was done |
|---|---|---|
| 1 Last zuerst senken | House hugging the left edge with a bare step list and a plain meter | House at x = -2.95 with ground, heat haze, sun with real beams, occupants at true metre; staircase of five rows (load without measures, then steps 1-4), each with badge, name, bar of the remaining load, dashed ghost of what the step removed, live percentage and tag; step 1 lowers the blinds while the rays are cut at the lamellae and the blind heat radiates outward, the envelope outline draws; step 2 night: moon and stars, blinds up, cool air in at the lower and warm air out at the upper window, house tints cyan; step 3 windows closed (crosses), MVHR unit under the ridge with supply and extract ducts hugging the roof and heat-recovery tag (eta_WRG = 80 %), chip morph untouched; step 4 ceiling-hung cooling unit (catalog split unit, 0.85 m) with cold air jets and badge 4. Shares 100 / 55 / 40 / 25 / 12 % stay schematic (labelled "schematisch") |
| 2 Sorptionskühlung | DIN reference collided with the heading, two tags touching, plant small and no air-state data | Reference wrapped to two lines, tags staggered and the evaporative tag on two lines, humidity ratio readout under every temperature, live air-state profile under the plant (temperature and humidity at the four stations, drawn station by station and faded out when the solar part enters), panel for the last step lowered |
| 3 Komfortstrategie | Flow chart centred in a canvas with empty left and right | Day profile of the outdoor air (cyan where cooler than the 26 degC room = open, orange where warmer = close) at the top left with a moving cursor that sweeps the day at the question, jumps to the night for "ja" and to 15 h for "nein"; room-temperature chart at the top right appearing with "nein" (bare room reaches 35 degC, shaded heavy room opened at night stays at 26 degC); flow chart, token and morph untouched |

Tests (`🧪️tests/🐍️.py`, 17 green): old window/blind/envelope/narration tests kept (house moved), staircase shares and bar geometry, row text boxes disjoint in three tracker states, house/sun/beams in the frame, MVHR ducts on the roof underside and clear of the occupants (point-in-box), cooler under the deck, enthalpy of wheel and humidifier equal (`moist_air_enthalpy`, scipy `brentq` for the dry-air temperature), exchanger keeps humidity, profile dots over their stations, crossing hours 10.14 / 19.86 vs `brentq`, room response vs `solve_ivp` over six days (amplitude and peak hour), chart text boxes disjoint.

## Text collisions (LAYOUT_CHECK=1 on every beat)

The final renders (`v9` heating-comparison, `v10`/`v11`/`v12` summer-strategy) report no text-on-text, text-on-line or off-frame hit except bounding-box false positives. Earlier iterations found and fixed: Q_l/Q_S/Q_i labels touching and the Q_l label clipped at the frame edge (heating B1); "Komfort"/"26" overlapping the limit readout and the Delta label (B2/B3); leader through "Raumtemperatur"; stack labels touching and leader through "1260 W" (B3); condensate tag on "Außenluft"; "Aktive Kühlung" label on window and worker (replaced by badge 4); chip on the ground line; humidity tags on the profile lines (replaced by readouts under the temperatures); tick label vs unit label and the mass chart clipped at the right edge (day charts); evaporative tag touching "Abluft" and the staggered heading.

| Beat | Text collisions |
|---|---|
| heating-comparison 1 | none |
| heating-comparison 2 | none (false positives: "Komfort", "26" against the house-group bounding box) |
| heating-comparison 3 | none (false positives: shading chip, mass chip and "= 5470 W" against the house-group and roof-polygon bounding boxes) |
| summer-strategy 1 | none (false positive: the chapter-5 chip against the envelope outline's bounding box; it clears the wall at floor level) |
| summer-strategy 2 | none |
| summer-strategy 3 | none |

Layout tests (all states of the trackers, no overlap at 0.02 u margin, inside the frame): heating-comparison `CoolingComparisonTextCollisionTest` (balance labels in four states, thermometer texts at five temperatures, coil panel in three states, load stack, callouts), summer-strategy `SummerStrategyStaircaseTest.test_row_texts_keep_apart...`, `SorptionStateTest...legend_and_humidity_readouts...`, `DayChartTest.test_chart_texts...`.
Caption notices "caption has N lines" from the checker come from the Text glyph split of math in the caption and are pre-existing.

## Not mine / pre-existing failures

* cooling `🧪️tests/🐍️` (4 errors: `SEMIO_TEACHING_OUTPUT_ROOT` unset)
* visuals `scenes` (heating plant, solar readouts: other clips), `staffage_only` (mirror and allow-list entries of other clips), morph tests need `jsonschema`
* Declared in `🔣️staffage_only.json`: `_room_thermometer` (comfort band and limit line on the thermometer scale).

## Open points

* Frames reviewed at 854 x 480; final-quality line weights of the chart text (LABEL - 4 pt) not re-checked at 1080p.
* The AHU stays 0.66 m tall (true metre) and is small by design.
* Summer-strategy shares (55 / 40 / 25 / 12 %) are schematic and labelled; the day-profile and room-response constants are illustrative (sine day, first-order room), derived and tested, not measured data.
* No new casts (bun unavailable): outdoor summer staffage is limited to haze and ground; no trees were added.
* Posters under `🖼️posters/` were not regenerated.
