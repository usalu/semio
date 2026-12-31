# Full pass: energy balance (demand) video, night of 2026-12-28

Clips in `🎓️teaching/🏛️architecture/⚡️energy/📊️demand/🎬️clip/`. Method: baseline render of all 25 scenes at 480p15 with `LAYOUT_CHECK=1`, contact sheets, defect list, fix, draft render, final render at 480p15, full set of sheets of the final code (one frame per 1.5 s wherever the picture changed). A brightness probe over every final render finds passages in which Manim draws the still picture twice.

"Sheets of final code": "yes" means every sheet of the final render was looked at. "yes *" means every sheet was looked at, then one more small detail was corrected and rendered again; of that last render only the changed passage was looked at, the rest is unchanged code.

## Shared addition

`in_place(transition)` in the visuals module (new, test `🎨️visuals/🧪️tests/🪄️in-place`): plays a declared transition without travel. The source fades out where it stands, the target fades in where it belongs. Used for all highlight rings (correction 18: a ring never stands between two terms) and for every formula row or number that used to fly across people, bars or other text (correction 14). Transition ids and documents stay as they are.

## Scenes

| Scene | What was wrong | What changed | Checker | Sheets of final code |
| --- | --- | --- | --- | --- |
| roadmap Beat1 | nothing | unchanged | clean | yes (baseline = final) |
| recap Beat1 Bilanzgrenze | front-view radiator; small house beside an empty half; labels flew across the house | side radiator under the window, larger rooms, two columns hinein/hinaus that fill as each flow is named | clean | yes |
| recap Beat2 Verlustseite | formula letters travelled through the house; the ring stood between two terms; the air volume was only a word | load chain and half-air-change volume drawn in the room, window opened for ventilation, ring fades from term to term, unit always on screen | clean | yes * |
| recap Beat3 Gewinnseite | floor bands floated above the floors and nothing visibly fed them | monitor, person, lamps and reader warm the room one after the other; bands lie exactly on both floor lines, grow with every source and become Q_i; utilisation as a graph | clean | yes |
| recap Beat4 WinterUndSommer | two abstract scales without a house; values stood on lines | house with low January and high July sun, live kWh over the bars, January outline stays for comparison | clean | yes |
| regulations Beat1 GEGundNormen | empty centre, two loose text boxes | house with its Q_P bar and one card for the law, one for the method, equal widths; connecting arrows start below the box instead of inside it | clean | yes * |
| regulations Beat2 Monatsbilanz | bars left their month and the axis during a highlight, curves used another month axis than bars, pairs overlapped, blue bars jumped ahead when the chart slid | one month axis for bars, curves, cursor and lanes; a highlight only lights up; chart slides as one; every legend entry changes together with its bars; ring exactly on one term | 1 line, false positive (ring fades in beside the formula box) | yes |
| regulations Beat3 Klimadaten | temperature and sun shared one scale; curve beside the month centres | own labelled axis for the irradiation, points on the month centres, thermometer and sun of the house follow the cursor | clean | yes |
| regulations Beat4 Gradtagszahl | hatched areas drifted against the curve; long text without picture | area between 20 °C and the curve grows with the cursor, heating season as a band on the axis, cold and mild winter as two areas | clean | yes |
| demand-power Beat1 LeistungUndEnergie | small chart; the curve vanished and was redrawn on every sweep; labels at the frame edge and over the curve | wide chart, the year stays drawn and only the point travels, area fills with the storage gauge, labels beside the peak and inside the area | clean | yes |
| demand-power Beat2 Normheizlast | right half empty for 35 s; only one heat-loss path; 'only losses count' touched the eave | checklist 'Was die Norm zählt' (losses yes, solar no, internal no) fills beside the house, losses through walls and roof, example day ramps the outdoor temperature | clean | yes |
| demand-power Beat3 Jahresdauerlinie | month and hour labels lay on top of each other during sorting; 'Last' and 'Bedarf' over the curve | months leave before hours come, hour axis carries its unit, labels free of the curve | clean | yes |
| demand-power Beat4 RichtigAuslegen | load point froze after the cycling passage; generator, control and storage only as words | point follows to the end, three pictures for generator, control, storage | clean | yes |
| system-losses Beat2 Übergabe, Verteilung, Speicherung | front-view radiator, diagonal ground ticks, sofa over the energy band | side radiator with thermostat at the wall, soil band, one continuous energy band from the boiler to the room | clean | yes |
| system-losses Beat3 Erzeugung | small plant; chimney beside the boiler; 'Brennwertkessel' touched its symbol | plant 1.5 times larger, flue on the boiler socket, heat recovery loops back into the boiler, label column wide enough | clean | yes |
| system-losses Beat4 Anlagenaufwandszahl | left cluster with an empty right half; frame cut through the reading; 'Erzeugung' and 'Wärmepumpe' printed over each other at the end; small meters | gauges over two thirds of the width, frame around the whole row, meters twice as large, panel clear of the caption | clean | yes * |
| primary-energy Beat1 DreiBilanzgrenzen | two-line note lay on the roof for a third of a second; front radiator; diagonal ground ticks | note stands readable beside the house, side radiator, soil band, all arrows on one scale | clean | yes |
| primary-energy Beat2 Primärenergiefaktor | 24 s of formula and an empty axis; 'Vorkette' squeezed between two bars | one kWh at the meter grows to f_P kWh at the source before the first carrier appears; label beside the value | clean | yes |
| primary-energy Beat3 Rechenbeispiel | Q_P stood on the f_P gauge; legend flashed up again over the closing note | gauge takes the place of the house, legend leaves once, words of the legend no longer fade in through the note, 'Primärenergie' clear of the frame edge, the two closing equations are separated by the word 'gegen' | clean | yes * |
| primary-energy Beat4 Referenzgebäude | 'these numbers' were not shown; tiny 65 % gauge at the eave | 154 and 56 with an open limit line first; the reference building no longer slides through the design: first the same dimensions appear beside it, then the house inside them; gauge twice as large | 3 lines, intended (the strike through the abolished 65 % rule) | yes * |
| certificate Beat1 Bedarf oder Verbrauch | sheet alone; two formulas printed over each other | buyer and tenant face the sheet, formulas follow one another | clean | yes |
| certificate Beat2 Die Skala | 23 s of empty space above the band; two rings at once; old sheet stayed on screen | house, meter and arrow show that the band measures at the meter, not in the room; one ring at a time; electricity yellow and system losses orange as in the other scenes (both were dark red) | clean | yes * |
| certificate Beat3 Pflichtangaben und Folgen | front radiators, letters flew across the house, diagonal ticks | side radiators, soil band, buyer and tenant between the two houses, letters appear in place | clean | yes |
| practice Beat1 Berechnung vs. Abrechnung | thin bars in an empty canvas; sun on the windowless side with rays ending at the eave; the legend still said 20 °C while the room had 22 °C | house first, sun on the window side, thick bars filled segment by segment, table Norm / Haushalt, tilted and wide window, cloud dims the rays, small house with thermometer for prebound and rebound; the house is gone before the diagram is drawn, old card gone before the new one | clean | yes * |
| practice Beat2 Hydraulischer Abgleich | front radiators; water ran across their front; notes crossfaded over each other | side radiators on the wall, supply enters at the top and return leaves at the bottom, both pipes named, panel clear of the caption | clean | yes |
| practice Beat3 Serienabschluss | icons off centre; 'Wärmepumpe' and counting value over each other; gas formula stayed while the heat pump was discussed; two people faced the same way on a red line | icons centred, own formulas for the heat pump (0.31 and 1.8), gas badge stays, furnished house in January, landlord and tenant face each other on soil; label at the meter clear of the 'Quelle' line, electricity yellow | clean | yes * |

## Tests

- New: `🎨️visuals/🧪️tests/🪄️in-place`, `⚖️regulations/🧪️tests/↔️slide-together`.
- Changed to the corrected behaviour, none weakened:
  - `⚖️regulations` chart-bounds (adds the gap between neighbouring months and forbids a second month axis), chart-layers, monthly-chart, sun.
  - `🧪️tests/🛋️staffage-density`: a highlight must leave the bounds of every bar unchanged at five moments (before: top scaled by 1.12); practice rooms check side radiator at the wall, both pipes, shelf, occupant, thermometer in this order.
  - `♨️system-losses/🧪️tests/♨️radiator-person`: side view instead of front view.
  - `🏭️primary-energy` scale (`_derrick(...)`: the scene was right, the test still expected the old name `G` instead of `ground_y`; radiator side view), formula-kinds, ground.
  - `🧪️practice/🧪️tests/🌡️practice-therm`: position follows the house. `🧪️tests/🛡️guard`: the entry for the rotating sash is gone with the code.
  - Shared: `🐍️integration.py` and `🔣️integration.json` (side radiators in certificate and practice), `🔣️staffage_only.json` (reasons for the mirrored figures in four demand clips).
- Run times: `season-chip-to-summer` scene right, document corrected; `rest-shrinks-by-credit` document right, scene corrected.

  - `🔣️staffage_only.json`: chart card `_card` of demand-power listed with a reason. New cast `demand-practice-shower` (the existing shower head on the 25 K colour range of the other objects in the scene, as `test_thermal_span` asks).
- Result at the end: 30 demand test files, 83 tests, all green. Shared `staffage_only`: no finding in a demand clip any more, the remaining ones lie in other chapters. Shared `integration`: 14 findings, none in a demand clip.

## Open points

- Checked at 480p15 only; the stills on the desktop are enlarged from 480p. The final 1080p60 render has not been made here.
- Posters were not regenerated (needs the `repo` tool, which this machine does not have).
- The older oak in `🏭️primary-energy` Beat 1 and Beat 2 stays: it is the fuel wood of the source and of the carrier list, not decoration (correction 5).
- Opening a window is shown by exchanging the closed and the open sash; the sash does not swing.
- The front-view cast `shared-radiator-thermostat-front` is used by nobody since the radiators are drawn from the side; `course_staffage` reports it. It can be deleted from the shared manifest, which was outside this task (additions only).
