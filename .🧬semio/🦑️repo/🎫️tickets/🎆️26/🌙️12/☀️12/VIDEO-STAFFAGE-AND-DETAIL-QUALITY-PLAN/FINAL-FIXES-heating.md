# Final Fixes Heating (findings H1 to H27 and E1)

All facts, numbers and formulas unchanged. "Watched" = preview with the German recording, looked at in frame sheets, denser where something moves.

| No | Scene | What was done | Watched |
|---|---|---|---|
| H1, H13 | physics `Beat6_ThermischeMasse` | already fixed by the other agent, not touched | no |
| H2 | fundamentals `Beat9_WaermestromFormel` | The outro starts with the bare wall, U = 1.43 and the full bar for "rund 2060 W". Insulation, U = 0.16 and the small bar come with "Gedämmt". | yes |
| H3, E1 | calculation `AnlagenVerluste` | Storage tank moved right, "unbeheizter Keller" stands centred between wall and tank with at least 0.2 u on both sides; a test keeps it so. | yes |
| H4 | fundamentals `Beat1_DreiWegeDerWaerme` | Outdoor air stays at 0 °C. The room drops from 20 to 19 °C and is back at 20 °C when the heating is named. | yes |
| H5 | conduction `Beat6_Waermebruecken` | Both brackets at the corner are labelled "d". | yes |
| H6 | convection `Beat1_LueftungImWinter` | The house has a ventilation unit with supply and exhaust duct through the wall and down to the ground floor. The exchanger box beside the diagram appears together with that unit as its enlargement, room on the left, outside on the right. | yes |
| H7 | solar `Beat1_VerlustZuGewinn` | House 0.18 u higher, "Boden 240 W" clear of the subtitle box. | yes |
| H8 | solar `Beat2_BestrahlungUndFlaeche` | The area line appears only at "Breite mal Höhe", each value when it counts. | yes |
| H9 | solar `Beat4_SaisonaleWinkel` | New sentence introduces F_W = 0.9, "schräger Einfall", with normal, ray and angle at the glass. | yes |
| H10 | solar `Beat8_Hauptgleichung` | Numbers kept. Label says: "ganze Platte, am Tag wirken etwa die oberen 10 cm". Depth 20 or 10 cm stays a question for the author. | yes |
| H11 | conduction `Beat5_Gebaeudehuelle` | The sentence names the roof first, then the ranking of wall, windows and door. | yes |
| H12 | fundamentals `Beat9`, internal gains | Two persons on the "2×" card, one word "Heizgerät" in voice and label. The suitcase-like icon is in the shared visuals module. The person values (120 W standing, 100 W resting, 120 W seated) are facts for the author. | yes |
| H14 | solar `Beat8` | η stands in the red surplus area when it is spoken. | yes |
| H15 | convection `Beat1` | Bar, formula and unit fade before the windows open. | yes |
| H16 | calculation `Scene2` | "· 1/1000 kW/W = 0,024" stands under the 24 h/d while the factor is spoken. | yes |
| H17 | solar `Beat1`, calculation `ReviewingHeatLosses` | Overview says "Außenwand mit Haustür 1055 W" (1003 + 52), solar 1 "Wand mit Tür 1060 W". Labels now add up to 2311 W. | yes |
| H18 | calculation `AnlagenVerluste` | Boiler stands on a base on the basement floor. | yes |
| H19 | calculation `AnlagenVerluste` | The row "Heizwärmebedarf" stays, its symbol is copied into the formula. | yes |
| H20 | conduction `Beat3_UWertUndGradient` | U and A fly on curved paths, the note "25 Felder" moved. | yes |
| H21 | solar `Beat3_GWert` | Pulses run only as far as the ray is drawn. | yes |
| H22 | fundamentals `Beat5_Zusammenfassung` | The three labels 0.09 u higher, 0.22 u above the panel. | yes |
| H23 | conduction `Beat3` | The wall fades after the change of the sentence. | yes |
| H24 | fundamentals `Beat9` | Two symbols: compact and spread building, thermometer for the room temperature. | yes |
| H25 | conduction `Beat4_WattVergleich` | The highlight covers fill and pores together, so the pattern stays. | yes |
| H26 | fundamentals 2 to 7, conduction 6, convection, internal gains 1, solar 8, calculation `AnlagenVerluste` and `Scene2` | House, section or zones come together with the title. The later steps keep their time, so the voice stays in step. 20:52 is the physics scene, not touched. | yes |
| H27 | calculation `AnlagenVerluste` | New closing sentence, the two avoided losses go pale, green arrows mark the smaller values, 0.9 s of movement at the end. No fade-out to an empty picture, because the render uses the last picture for the preview image. | yes |

## Also changed

- fundamentals `Beat5_Zusammenfassung`: "20 °C" and "Wärmestrom" in the temperature profile almost touched, now 0.5 u apart.

## Checks

- Pacing with the German recording, six full clips: longest pause 1.4 s, nothing cut off. Smallest gap between formula panel and subtitle 0.217 u (German). English measured for fundamentals and conduction only: 0.212 u.
- New German sentences: `AnlagenVerluste` "close", solar `Beat4` "slant". Changed: conduction `Beat5` (roof first), fundamentals `Beat9` ("Heizgerät").
- Final render needed for 22 scenes: calculation AnlagenVerluste, Scene2, ReviewingHeatLosses; solar 1, 2, 3, 4, 8; fundamentals 1 to 7 and 9; conduction 3, 4, 5, 6; convection 1; internal gains 1.

## Open for the author

- Person: 120 W standing, 100 W resting, 120 W seated.
- Concrete floor: 20 cm for the stored heat (5.3 kWh), 10 cm as "wirksame Schicht" (2.7 kWh).
- The heater icon in `_WATT_ICONS` / `_WATT_DEVICES` of the shared visuals module looks like a suitcase.

## Second look (H28, H29)

No text, number or length changed.

- **H28**, convection `Beat1_LueftungImWinter`: the air paths of the ground floor begin and end at the openings of the two ducts, 0.19 u above the transmission arrow. New test `test_ground_floor_air_of_the_unit_ends_above_the_heat_loss_arrow`.
- **H29**, calculation `AnlagenVerluste`: the dashed line is now computed from the house geometry (`_heated_shell`). Sides on the outer wall faces, bottom at the underside of the slab, top along the upper edge of the warm room. At the corners it follows the underside of the roof, with solid pieces. It is open at the flue and runs behind the window sills. New test `test_heated_shell_follows_the_house_and_crosses_neither_roof_nor_flue`.
- Render again: convection Beat1_LueftungImWinter, calculation AnlagenVerluste.

## Correct content, 2027

Applied from ANSWERS-AND-DECISIONS.md. Only changed clauses were recorded again (German).

**Scenes to render again**

| Clip | Scene | Change |
|---|---|---|
| conduction | Beat4_WattVergleich | 100 W belongs to a person sitting at rest: text, label and a seated reader instead of the standing figure; 1.4 tealights instead of "just under one and a half" |
| convection | Beat1_LueftungImWinter | backlink "Transmission" instead of "Modul 2" |
| internal-gains | Beat2_PersonenPhiP | 120 W with "leichte Arbeit im Sitzen", 80 W of it sensible; "sensibel" named once |
| internal-gains | Beat5_SummeUndDichte | useful area A_N instead of net floor area |
| solar-gains | Beat2_BestrahlungUndFlaeche | 400 W/m² named as south façade in winter; frame factor worded as reduction factor |
| solar-gains | Beat8_Hauptgleichung | only the top 10 cm of the slab store heat; irradiance named as south façade |
| calculation | AnlagenVerluste | spoken total equals the shown total; label names boiler and efficiency 0.95. Energy Balance shows this scene too |

**Numbers, old and new**

| Quantity | Old | New |
|---|---|---|
| Final energy, spoken | 14 000 kWh/a | 14 100 kWh/a (exact 14 063) |
| Storing slab depth | 0.20 m | 0.10 m |
| Storing mass | 9600 kg | 4800 kg |
| Stored heat | 19.2 MJ, 5.3 kWh | 9.6 MJ, 2.7 kWh |

Heating demand stays 11 500 kWh/a and generation loss 703 kWh/a. 11 700 no longer occurred.

**Decided**

- The formula keeps 1/0.95 - 1 and does not introduce the symbol e_g.
- 400 W/m² stays as an example winter value. CIBSE Guide A gives higher clear-day noon peaks for a south façade at 50° N, so it is not presented as a CIBSE value.
- The seated reader uses the cast `ventilation-need-reader-upright`: same figure and pose as the physics one, but on the 25 K colour scale of the toaster and the tealight.
- DIN V 4108-6 is still named as source of the method in several scenes.
- Module numbers remain in the output file names of the compositions (`Full_Modul2_…`), not on screen.
- The quiz still says "GModG (vormals GEG)" in an English text; it is outside the clips.
- Not previewed in their last state, because the disk stayed at about 1.2 GB: the reader on the 25 K scale in Beat4_WattVergleich and the shortened boiler label in AnlagenVerluste. Both were measured: same size as the previewed figure, and 4.4 instead of 5.4 units wide.

### Picture fixes H30, H31, H33 and the strokes of H32

- H30: the shelf in the floor plan stands 0.35 m further left and ends at the inner wall face. A test keeps every piece of furniture inside the floor.
- H31: `_plan_grid` builds the square-metre grid when it is shown and leaves out the box of the area label plus 0.06.
- H33: `_sections_to_devices` plays the registered transition in place: walls, pores and resistance values fade out in the first 0.7 s, devices and ground line fade in during the second 0.7 s. The total stays 1.4 s.
- Found on the way: the toaster faded in cold blue and jumped to orange at the end of the fade. It now arrives warm.
- H32: all 16 dimension lines in eight scenes were checked against every glyph; no stroke touches a label.
- Both open previews of the section above are done: reader and boiler label are fine.
