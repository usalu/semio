# Fixes after the independent review: Physical Fundamentals and Cooling

Finished on 28 December 2026. All fixes were rendered in preview and looked at, moving states included. The previews are deleted, no process is left running.

States
- **watched**: scene rendered after the change, passage looked at, good.
- **watched, then touched**: the finding was good in a render, but the same scene was changed again afterwards for the reason named; a new render is needed.
- **not watched**: the change is in the scene, no render of it has been looked at. Does not count as fixed yet.

## Physical Fundamentals

| Id | State | What was done |
|---|---|---|
| P1 | watched | `Beat1_Leistung` untouched. Looked at in the lead's sample video: the counter is gone before the yearly value appears, fixed |
| P2 | watched | First state is 10 °C outdoor air with COP 4; curve and counter use `_cop_at` (derivation below) |
| P3 | watched | Rays with the inner blind clipped to the glass (`_through_opening`). Beat 5 touched again: lens rows. Watched again after the last touch: good |
| P4 | watched | Single glazing drawn (one pane) and named, surface temperature from `_surface_inside` (derivation below) |
| P5 | watched | "· 28 K" instead of the inner equation, pulses by colour. Beat 2 touched again: ray clipping |
| P6 | watched | 38 °C from the start, only the energy grows. Correction: the shared flow helper overruled the rate function, so 12, 23 and 35 °C still climbed by. Now 38 °C is reached at once and stays |
| P7 | watched | Old tick labels leave before the scale moves |
| P8 | watched | Line breaks in five German captions, list below. The breaks in `Beat1_Leistung` belong to the lead. Except the breaks in Beat1_Leistung, which come with the new text |
| P9 | watched | Same plume for both people, ends below the slab. Beat 3 touched again: bar labels moved off the bars. Bar labels watched: clear of the bars. Text change "Licht 3 W" to "Licht → Wärme 3 W" now via `in_place` (was garbled for half a second) |
| P10 | watched | Power panel and glazing labels leave before the lens opens. Watched again after the last touch: good |
| P11 | watched | Lens moved out (5.4, 0.7, radius 1.55), leader runs below the room. Watched again after the last touch: good |
| P12 | watched | Label "hier: Zweifachglas" with 0.60 beside "Dreifachverglasung ≈ 0,5" of the caption. Watched again after the last touch: good |
| P13 | watched | Space before F_C. Watched again after the last touch: good |
| P14 | watched | Heading "Raumtemperatur θ_i", "Raffstore außen / innen" below the thermometers. Watched again after the last touch: good |
| P15 | watched | Boiler hangs on the wall |
| P16 | watched | Arrows for both flue-gas labels |
| P17 | watched | Air enters through the tilt gap. Beat 6 touched again: "Phasenverschiebung" moved off "θ in °C" |
| P18 | watched | Water level falls with the latent heat (`_water_left`), old panel removed |
| P19 | watched | Picture starts by day |
| P20 | open, shared module | `🏗️authoring/🗺️roadmap/🐍️.py`: the six cards already use the full width, (13.4 - 5 * 0.3) / 6 = 1.98, only the height can grow. `build_roadmap` uses the module constants 2.7 (card height) and 0.6 (row centre) and a fixed pictogram height of 0.9. Needed: optional class attributes on `RoadmapScene` for card height, row centre and pictogram height, passed on to `build_roadmap`. Physics has no bracket and no hand-over chips, so 3.9, 0.35 and 1.9 fit (top 2.3, bottom -1.6) |
| P21 | partly, author | Texts enlarged where there was room. Rest lies in the clip, not in a shared module: the second explanation of the zeros (Beat 2, clauses `zeros`, `prefix`) can only be shortened together with its text |
| P22 | watched | Looked at in the sample video: break mark appears together with the bar passing 2.2 kW, fixed |
| P23 | watched | Frame fits the COP bar |
| P24 | watched | Valve symbol from two triangles |
| P25 | watched | Norm lines moved down |
| P26 | watched | J and kWh shown together in Beat 8 |
| P27 | watched | Label at its point; 7.2 − 3.8 = 3.4 g |
| P28 | watched | Window with frame, glass and gap |
| P29 | watched | Dimension line ends at the axis |

## Cooling

| Id | State | What was done |
|---|---|---|
| C1 | watched | Labels leave before the card (17-26 s checked at 4 frames per second). Beat 1 touched again: ray clipping, thermometer foot |
| C2 | watched | No outward heat at 32 °C outside; heat stays in the house. Beat 2 touched again: ray clipping. The tracks of the trapped heat ran through slab and roof; they now turn before every surface. The faint lines of these tracks still ran through walls and slabs, because an arrow tip turns the whole U-shaped line; tips off, lines and particles now coincide. The ground-floor track runs above the shelf |
| C3 | watched | Neutral standing person in the common colours |
| C4 | watched | Bed with legs on the floor line (`_bed`) |
| C5 | watched | Ripples follow the visible body (`_body_x`). A last flaw found: when the running clip started over, the ripples stood for a frame at the old place; they are now drawn after the body has moved |
| C6 | watched | Old values leave before the box |
| C7 | watched | Values created at the bar (`_balance`) |
| C8 | watched | Spectrum strip leaves before the card |
| C9 | watched | Area reading leaves before F_F |
| C10 | watched | Marker and label appear at their final place |
| C11 | watched | Old group leaves before the new one |
| C12 | watched | Neutral person, ripples from every source in step |
| C13 | watched | Only borders pulse, token rides only along the arrows |
| C14 | watched | "η = 0,9" shown |
| C15 | watched | Leader starts beside the text; look again in the new render of comparison Beat 2. The leader still touched the first letter, now 0.07 away |
| C16 | watched | Sun and thermometer start with the sentence |
| C17 | watched | Scene raised, label centred on its segment; check the height of "Q̇_T = 680 W" |
| C18 | watched | Larger figures. Φ in the caption against Q̇ in the formula: author question |
| C19 | watched | 120 W stands beside the person |
| C20 | watched | The single person is gone before the grid appears, the result stays 4 s |
| C21 | watched | Devices 322 W + light 40 W = 362 W beside the room |
| C22 | watched | Each term lights its source and its bar segment. Beat 4 touched again: the third chip lay on the formula panel (from 59.9 s), chips now have two lines at most. The two-line chips then reached the bar labels; the bar stands 0.45 further right |
| C23 | watched | Equal chips in Beat 4 and 5, see C22 |
| C24 | watched | "hier im Bild: 1 von 10 Arbeitsplätzen", bar for 10 workplaces |
| C25 | watched | Heat arrows end at the inner surface. Beat 1 touched again: the areas leave before the temperature axis appears, the letters U and A fade instead of growing out of the walls, 26 °C no longer touches the profile line |
| C26 | watched | Dimension raised |
| C27 | watched | Formula earlier beside the house. Beat 3 touched again: exchanger title raised, it overlapped "Außenluft" and "Abluft" at 54.5 s |
| C28 | watched | Air exchange inside each storey, in transmission-humidity Beat 3 (touched again, see C27) and summer-strategy Beat 1 |
| C29 | watched | Plate exchanger drawn with four air streams (derivation below); title overlap corrected and watched |
| C30 | watched | "Video Lüftung · Kapitel 4", old group cleared. Caption wording: author question |
| C31 | watched | Card calls 800 W/m² the design value, highest peak; number unchanged. Author question. Card a little wider, its text had 0.08 to the frame |
| C32 | watched | Rays clipped to the glass (`_sunlit`, `lit_band`) |
| C33 | watched | Room stays beside the formulas, balance larger, on a stand. The formula panel crossed the corner of the room while it appeared; the room now comes after it |
| C34-C36 | watched | Scene raised; sun leaves before the moon; ducts reach façade and both storeys |
| C37 | not changed | Author's wording, question below |
| C38 | watched | Wider gaps, arrow from supply/extract air to active cooling added |
| C39 | watched | Arrow enlarged |
| C40 | watched | Loss arrows end before the bar |
| C41 | watched | Layer labels leave before the room is furnished |
| C42 | watched | Correction: the ellipses were still there; figures now leave first, then scale and dots appear (`in_place`). Seen again: figures gone, then scale and dots |
| C43 | watched | Boxes aligned, open laptops. Beat 3 touched again: boxes 0.15 lower in height, they stood 0.12 above the formula panel |
| C44 | watched | Label and air path at the inlet |
| C45 | watched | "=" added; the gap behind it was missing, corrected. The gap in front of "=" was then wider than behind it; now even, checked as a still. Roof label raised, the peak dot touched it |
| C46 | watched | Smooth sun path, south curve peaks at noon |
| C47 | watched | "11:00 Uhr" in physics Beat 6 |
| C48 | watched | Rings stay on their side of the fraction line |
| C49 | watched | Product from the rounded factors, 24 000; text swaps without broken glyphs |
| C50 | watched | Chart and coil labelled from the start; still no scale, the values stand above the stations. Beat 2 touched again: line breaks of labels, chart leaves before the solar part |

## Derivations

- P2: the lift of an ideal heat pump is in the denominator, COP(θ_e) = 4 · (35 − 10) / (35 − θ_e). 10 °C gives 4.0, 2 °C gives 3.03, −10 °C gives 2.22. 4 at 10 °C is the energy balance already in the scene, 35 °C its heating water.
- P4: θ_si = θ_i − U · R_si · (θ_i − θ_e) = 20 − 5.8 · 0.13 · 25 = 1.15 °C, with θ_e = −5 °C.
- C29: supply air 32 − 0.8 · 6 = 27.2 °C, exhaust air 26 + 0.8 · 6 = 30.8 °C; sensible rest 0.2 · 450 = 90 W.
- C46: sun evenly on a great circle, noon elevation 62°. South at noon 471 W/m² and roof peak 800 W/m² are unchanged.
- C49: 30 · 800 = 24 000; · 0.7 · 0.15 · 0.6 = 1512, shown as 1510 W.

## Tests

Last full runs after the last edit of each clip, output folder of its own each time:

| Clip | Result |
|---|---|
| physics fundamentals | 17 of 17 |
| heating-comparison | 21 of 21 |
| internal-gains | 25 of 25 |
| transmission-humidity | 18 of 18 |
| solar-radiation | 18 of 18 |
| system-sizing | 18 of 18 |
| summer-strategy | 23 of 23 |
| cooling chapter | 4 of 4, the two outdated ones now test the current scenes |
Changed expectations, each because the picture was changed on purpose: comparison `beams.required` and summer `narration.required` follow the source text; the summer duct test measures the real duct runs (it checked an empty object before); solar floor patch starts at the ray over the inner sill edge; sizing balance has its new size; internal-gains outdoor person is the standing one; physics COP point at -10 °C is 2.22.

### Shared visuals tests, run once besides

Passed: `🐍️.py` 32, `captions` 2, `cooling_kit` 13, `scenes` 15, `section_consumers` 9, `labels` 5, `transforms` 2.

Failing, all outside the clips; nothing was changed there:
- `course_staffage`, `test_every_clip_names_only_manifest_casts_and_every_cast_is_named_by_a_clip`: six casts are no longer used by any clip. From this pass: `physics-fundamentals-valve` (P24), `physics-fundamentals-window-section` (P28), `shared-person-fanning` (C3, C12). Not from here: `shared-radiator-thermostat-front`, `ventilation-furnishing-table`, `ventilation-volume-blackboard`. Needed: take them out of the staffage manifest.
- `integration`, `test_authored_captions_fit_in_both_languages`, 60 cases: the test data hold older caption texts. The captions of physics and cooling have the same wording as in the last commit.
- `media_staffage`, `test_each_checkpoint_observes_authored_content_changes_without_manual_cache_resets`: the package `jsonschema` is missing on this machine.
- `staffage_only`, 16 cases. From this pass, all because a picture was changed on purpose; each needs an entry with a reason in `🔣️staffage_only.json`:
  - rule_a: internal-gains `_bed` (C4, no bed in the catalogue), transmission-humidity `_plate_exchanger` (C29, diagram of four air streams; the heating clip has the same entry for `_exchanger`), system-sizing `balance_stand` (C33, stand of the balance diagram), physics `_expansion_valve` (P24, valve symbol), physics `pot_water` (P18, water level that falls with the latent heat)
  - rule_c: transmission-humidity `_plate_exchanger`, physics `_expansion_valve`, `Beat7_SensibelLatent.construct.pot_water`, `Beat2_EnergieImAlltag.construct`
  - rule_c: the entry internal-gains `Beat2_HumanFactor.construct` is no longer needed
  - `test_thermal_span_every_scene_draws_its_thermal_casts_on_one_span`, physics Beat 1 and Beat 8: lamp (25 K) and kettle (78 K) stand in one scene. Needs a lamp cast on the 78 K span in the manifest.
  - Not from here: demand `scenery`, `practice` `_rear_window`, `primary-energy` `Beat1_DreiBilanzgrenzen`, heating `internal-gains`.

## Caption corrections

No wording was changed. Only line breaks, German only, so that number and unit stay together:
- physics Beat 2 `shower` after "30 Liter Wasser,", `prefix` after "Mega = Million,", `world` before "Die Welt"
- physics Beat 7 `water` before "kostet rund 419 kJ", `curve` before "bei 30 °C"
- heating-comparison Beat 1 `outro`: a break tried there made three lines and was taken back; "DIN/TS | 18599" still splits, for the new text

## Questions for the author

1. C37: "Keime mutieren; bevorzugt überleben die schädlichen" is scientifically doubtful. Keep it?
2. C18: the caption says Φ, the formula Q̇. Which symbol?
3. C30: "Fenster-, Quer- und Nachtlüftung folgen in Kapitel 4" points to the earlier ventilation video. Is "folgen" meant?
4. C29: the caption says condensation also exchanges latent heat. With extract air of 26 °C the outdoor air never gets down to its dew point of 20.3 °C, so nothing condenses in this example.
5. C31: 800 W/m² is the highest peak (roof). A south façade has about 470 W/m², east and west about 616 W/m²; the design load would be clearly smaller. Keep 800?
6. P12: the caption speaks of triple glazing (about one half), the calculation uses double glazing (0.60). One glazing for both?
7. P21: shorten the second explanation of the zeros?
8. Laptop in physics Beat 3 has no ripples and counts as switched off; the outdoor passer-by in winter has none either. Agreed?

### Beat1_Leistung, state after the picture fixes

Watched in a new preview. "P in W" to its definition, vacuum cleaner to kettle to shower, and all watt-axis labels now change one after the other (`in_place`); nothing blends any more. Open: the mouse pointer covers "An" for about 0.3 s. `cursor_click` in the shared presentation module always aims at `target.get_center()`; it needs an optional aim point. The caption breaks come with the new text.
