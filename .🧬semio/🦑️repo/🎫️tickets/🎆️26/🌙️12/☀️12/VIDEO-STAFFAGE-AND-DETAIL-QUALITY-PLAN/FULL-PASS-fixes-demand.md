# Energy Balance (demand): fixes of the independent review

Finished on 2026-12-28. Every changed scene was rendered in preview at 6 frames per second and looked at after its last edit.

Status words
- **done, watched**: edited, rendered, passage looked at.
- **done, not watched**: edited and the file compiles, but no render has been looked at. Does not count as fixed yet.
- **not started**: nothing changed.
- **report only**: not ours, shared code or the author's text.

## Must fix

| Id | Status | What |
| --- | --- | --- |
| E1 | done, watched | regulations: one `glow` for reader, person, lamp and radiator, one colour |
| E2 | done, watched | demand-power Beat2: `_heat` ripples lamp, reader, person; person moved between radiator and sofa |
| E3 | done, watched | demand-power Beat3: axis label further from the dot, pulses smaller |
| E4 | done, watched | primary-energy Beat4: both houses ripple as soon as they are furnished. Render stopped with "no space left on device" |
| E5 | done, watched | certificate Beat1: lamp ripples too, sleeper placed; "20 °C" clear of the wall |
| E6 | done, watched | certificate Beat2: pulse of the outline only (`border_pulse`) |
| E7 | done, watched | practice Beat1: label clear of the green zone |
| E8 | done, watched | practice Beat3: rays end at the glass, slab or floor |
| E9 | done, watched | practice Beat3: boiler ripples with person and radiator |
| E10 | done, watched | practice Beat3: old formula gone before the new one, seen at 74-79 s |

## Should fix

| Id | Status | What |
| --- | --- | --- |
| E11 | report only | roadmap layout is shared; "Kältebedarf" against "Kühlbedarf" is an author question |
| E12 | done, watched | recap Beat1: loss arrows and streams cross the envelope from the word "kreuzt" on and through `erhaltung`; house 1.0 instead of 0.9 |
| E13 | done, watched | recap Beat1: supply stream removed, Q_h leads to the radiator inside, which ripples |
| E14 | done, watched | recap Beat2: lower window open while Q_V is shown, no air stream drawn, the transmission stream skips the open window; closed again for the transmission part |
| E15 | done, watched | recap Beat2, Beat3: surfaces, bridge dots, patches and heat pack fade out in place, the block fades in at the stack |
| E16 | done, watched | recap Beat2, Beat3: the whole formula stands from the start, terms not yet explained at 30 %; sources radiate through every hold |
| E17 | report only | caption text, author question |
| E18 | report only | caption number, author question |
| E19 | done, watched | recap Beat3: column label becomes η·Q_g + Q_h with the red block |
| E20 | done, watched | recap Beat4: "Januar" before the bars, sun pulses in the holds |
| E21 | done, watched | recap Beat4: bars, label Q_g and card change together to July (1054, 713), then η_c shortens the losses to 560, gap returns in `juli_ueberschuss` |
| E22 | done, watched | one sun angle through `daylight`, clipped at glass, slab and furniture |
| E23 | done, watched | recap Beat3: canopies; the highest ray of each window ends on its canopy, the top of the glass is shaded |
| E24 | picture done, watched | chart in regulations marked "schematische Darstellung"; the caption conflict is an author question |
| E25 | done, watched | regulations Beat1: loss arrows and ripples keep running |
| E26 | done, watched | regulations Beat1: one card template, no spokes |
| E27 | done, watched | regulations Beat2: annual bar "≈ 11 500 kWh/a", "eigener Maßstab" |
| E28 | done, watched | regulations Beat2: bars fade in at their place (`_credit`, `in_place`) |
| E29 | done, watched | regulations Beat3: south and north series with key "(schematisch)" |
| E30 | done, watched | regulations Beat4: `_day_sweep` in the still passages |
| E31 | done, watched | demand-power: `_plot_samples` keeps the coldest hour, peak at 6.08 kW |
| E32 | done, watched | demand-power Beat2: ground band, larger text, loss streams run |
| E33 | done, watched | demand-power Beat2: room frame `in_place` |
| E34 | done, watched | demand-power Beat2: tilted windows in `lueftung`, no air arrows |
| E35 | done, watched | demand-power Beat4: starts with the finished curve and "Anlage zu klein? / zu groß?"; "Defizit" moved clear of the running dot |
| E36 | report only | heating clip and caption values |
| E37 | caption corrected | see caption corrections; wording of the idea is an author question |
| E38 | demand-power done, watched | year sum of the drawn curve is now 11 501 kWh/a; heating clip not ours |
| E39 | report only | heating clip |
| E40 | done, watched | system-losses: soil beside and under the cellar, label inside |
| E41 | done, watched | system-losses Beat2: pipes, tank, boiler, meter from the start |
| E42 | done, watched | system-losses Beat2: legend with swatch in the band's colour |
| E43 | done, watched | system-losses: distance of "=" to the fraction, common baseline |
| E44 | done, watched | heat pump drawn from the front with fan (`outdoor_unit`) in demand-power, system-losses, primary-energy |
| E45 | done, watched | system-losses Beat3: frame clear of the soil |
| E46 | done, watched | system-losses Beat4: one flue tube over the roof |
| E47 | done, watched | system-losses Beat4: stage icons with ripples at the right |
| E48 | done, watched | primary-energy Beat1: boiler and annex before the flow, heat pipe in the slab |
| E49 | done, watched | primary-energy Beat1: source appears with its boundary |
| E50 | done, watched | primary-energy Beat1: inset label, transport pipe; "Transport" now sits over its pipe, clear of the meter lens |
| E51 | picture done, watched; caption report only | law note "Gebäudeenergiegesetz: seit 29.07.2026 GModG, vormals GEG" |
| E52 | done, watched | primary-energy Beat2: bars with the first sentence, carriers row |
| E53 | done, watched | primary-energy Beat2: taller table, larger icons |
| E54 | done, watched | cloud over soil block as icon in Beat2, cloud alone in Beat3 because the caption names the air; one name "Umweltwärme" |
| E55 | done, watched | primary-energy Beat3: boiler on the inner wall, heat pump outside at the wall, meters at the outer wall |
| E56 | done, watched | primary-energy Beat3: comparison steps and numbers in the split bar |
| E57 | done, watched | primary-energy Beat4: bars with "?" stay until `grenze` |
| E58 | done, watched | certificate Beat1 |
| E59 | done, watched | ground band in certificate Beat1, practice Beat1 and Beat2 |
| E60 | done, watched | axis, unit and values in certificate Beat1, practice Beat1 |
| E61 | done, watched | certificate Beat2 |
| E62 | done, watched | certificate Beat2 |
| E63 | done, watched | one Umweltwärme value and base tag |
| E64 | done, watched | certificate Beat2, Beat3 |
| E65 | done, watched | certificate Beat3 |
| E66 | done, watched | certificate Beat3 |
| E67 | done, watched | practice Beat1 |
| E68 | done, watched | practice Beat1 |
| E69 | done, watched | practice Beat2: four different people, windows, ripples |
| E70 | done, watched | practice Beat2: stream shows the flow |
| E71 | done, watched | practice Beat2: valves above the slab |
| E72 | done, watched | practice Beat2: "§ 60c"; name of the law is an author question |
| E73 | done, watched | practice Beat3: legend row and tags |

## Minor

| Id | Status | What |
| --- | --- | --- |
| E74 | recap ρ value done, watched; degree sign report only | ρ is now a row inside the ventilation card; the caption helper is shared |
| E75 | report only | formula and caption helper are shared |
| E76 | done, watched | recap Beat4: two arrows from outside point at the thin gap, Q_c beside them |
| E77 | recap and primary-energy done, watched; heating clip report only | values of the factor cards fade in finished instead of counting up from 0; heating clip not ours |
| E78 | done, watched | regulations Beat4: daily deviations have monthly mean zero |
| E79 | done, watched | demand-power Beat1: month names on one baseline |
| E80 | report only | line break of the shared caption helper |
| E81 | done, watched | system-losses Beat3: parts of the formula dimmed from the start |
| E82 | done, watched | primary-energy Beat2: one symbol f_P |
| E83 | done, watched | primary-energy Beat3: meters leave with the houses |
| E84 | done, watched | primary-energy Beat4: "0,55·120" beside the red bar |
| E85 | done, watched | recap Beat2: ventilation block one step darker than the wall block |
| E86 | report only | heating clip |
| E87 | done, watched | practice Beat1 |
| E88 | done, watched | practice Beat2 |
| E89 | done, watched | practice Beat3 |

## Found while watching, corrected and watched again

- regulations Beat1: the pulse of the law card still turned the letters into cream blots. `border_pulse` in the scenery now lights drawn lines only.
- regulations Beat2: "schematische Darstellung" lay on "zählt zur Kühlbilanz" and the January bar; it now stands over the unit.
- regulations Beat3: "0 kWh/m²" stood under Nord while the south bar grew; each bar now brings its own number. North rays end at the bookcase.
- demand-power Beat2: "Defizit" clear of the running dot; no "−0 °C".
- recap Beat1, certificate Beat1, practice Beat2, system-losses Beat3: distance of the formula panel to the caption at least 0.2.
- recap Beat4: the radiator no longer ripples in July; η fades in finished with 0,98; η_c starts at 1,00 and falls to 0,53 in step with the bar from 1054 to 560 kWh.
- certificate Beat1: "20 °C" clear of the wall.
- system-losses Beat2: pipes end at the devices, envelope hugs the storey, notes clear of the flue, no ripples left after the plant is gone, underfloor loop under the whole floor and its ripples behind the sofa.
- system-losses Beat3: bands end at the casing, boiler ripples while it burns.
- system-losses Beat4: the stage icons keep rippling in every sentence they stay for; "≈ 1,40" and "≈ 0,31" with room.
- primary-energy Beat2: formula panel 0.15 higher, clear of "Q_E = 1 kWh"; "f_P = ?" on one line.
- primary-energy Beat3: the green dots that fell from the cloud to the outdoor unit are gone, they read as an air stream; the unit stands closer to the wall and clear of the bar.

After-stills in `~/Desktop/semio-screenshots/full-pass/demand` are replaced for every changed scene.

## New shared scenery of the demand clips

`🏠️scenery/🐍️.py`: `daylight`, `solids`, `headroom`, `warmth`, `glow`, `warm_top`, `ground_band`, `outdoor_unit`, `border_pulse`. Registered in the guard and no-air-arrows cases.

## Tests

Last run after the last edit: all 30 demand test files and the 5 new ones, 35 files, 94 tests, all OK. No failing name.

Expectations changed because the picture was changed on purpose
- `⚖️regulations/🧪️tests/📊chart-layers`: requires `_credit(...)`, forbids `_carry(`, the bars no longer fly (E28).
- `🏭️primary-energy/🧪️tests/🟫rechen-ground` and `🟫rechen-formula-kinds`: boiler hangs on the wall, house scale 0.70 (E55).
- `🏭️primary-energy/🧪️tests/🔣️scale.json`: the side view of the heat pump is replaced by `outdoor_unit`, measured in the scenery tests (E44).

New: `🏠️scenery/🧪️tests` with `🌅️daylight`, `♨️warmth`, `🌀️outdoor-unit`, `🔲️border-pulse`; `🧪️tests/🔥️living-sources`. `💨no-air-arrows` also forbids the names `ambient_streams` and `p_ambient`.

## Numbers and derivations

- Transition month: Q_l 1638, Q_g 813 (Q_S 590 + Q_i 223), η 0.859. January: Q_l 3097, Q_g 459, usable 450, η 0.981. July: Q_l 1054, Q_g 713, η_c 0.531. All from the running example through the recap functions.
- Annual demand: losses 15 960, gains 3000 + 2000, Q_h ≈ 15 960 − 0.9 · 5000 = 11 460, rounded 11 500 kWh/a. Pictures use 11 500.
- demand-power curve: `GAIN_LIMIT` 11.85 gives a year sum of 11 501 kWh; design load 6.08 kW; 11 500 / 6.08 ≈ 1891 h.
- regulations chart: the drawn rests times 3097 sum to 12 096 kWh, so the chart is schematic and marked as such.
- Façade series: horizontal sum October to April 343 kWh/m², scaled to 270 south and 100 north.

## Caption corrections (German; the English text was already right)

- practice Beat2: "GEG Abs. 60c" to "GEG § 60c".
- demand-power Beat3: "Volllast läuft ein Gebäude …" to "Unter Volllast läuft ein Gebäude …".

## Questions for the author

1. E17: F_F = 0,70 is called "Rahmenanteil"; 0,70 is the glass share, the frame share is 0,30. "Glasanteil"?
2. E18: A_N = 60 m² for a house with 440 m³; 0,32 · 440 is about 141 m². Change it (Q_i changes too) or explain it?
3. E24: the regulations caption calls the July gains far too small, the recap has 713 kWh in July. Which statement should stand?
4. E11: "Kältebedarf" or "Kühlbedarf" for Q_c?
5. E51, E72: GEG or GModG in the captions?
6. E36: efficiency 0,95 (expenditure 1,05) in the heating clip against e_g = 1,18 for the gas boiler in system-losses.
7. E37: is "full load" meant as full-load equivalent hours?
8. E39, E38, E86 and part of E77 are in the heating clip `🧮️calculation`: "rund 14000" against 14 100, 11 700 against 11 500 kWh/a, sofa colour.
9. E74, E75, E80 need the shared font, formula and caption helpers.
10. E44: the staffage catalog has no front view of the heat pump; it is drawn in the scenery module for now.
