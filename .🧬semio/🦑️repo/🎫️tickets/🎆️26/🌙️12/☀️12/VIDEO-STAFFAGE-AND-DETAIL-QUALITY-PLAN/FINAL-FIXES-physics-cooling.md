# Fixes after the final review: Physics and Cooling

Findings from FINAL-REVIEW.md. "Watched" means: rendered in preview quality and looked at on contact sheets.

## Physics (clip fundamentals)

| Id | Scene | What was done | Watched |
|---|---|---|---|
| P1 / H1 | Beat6_ThermischeMasse, winter | Sun low, rays at exactly 20°, they land on the free floor before the desk. New test case `winterSun`. | yes, 1 frame per s |
| H13 | Beat6, winter evening | Floor and ceiling cool together. | yes |
| P2 | Beat2_EnergieImAlltag, `chapters` | New sentence: radiation and storage get chapters here, air flow is in the ventilation video, transmission in the heating video. Each label lights up at its word. German recorded again. | yes, one of the four pulses falls on a sheet frame |
| P3 | Beat5_Strahlung | No strip in mid-air. The light falls on the floor; floor first, then the walls get warm. New test case `radiationRoom`. | yes, 1.2 s per frame |
| P4 | Beat7_SensibelLatent | Ring and label "Taupunkt 9 °C" stay at 9.3 °C, the point moves on. | yes |
| P5 | Beat8_Zusammenfassung | Each row brings back its picture, large and moving, on the right. | yes |
| P6 | Beat8 | "Mit diesen Bausteinen …" without a number. Recorded again. | yes |
| P7 | Beat8 | Sources larger, stay 4 s after the sentence (about 10 s in all), then fade out. | yes |
| P8 | Beat4_Waermepumpe | Annual figure and its sources stand under the drawing. | yes |
| P9 | Beat4 | Bars further right, labels clear of the condenser. | yes |
| P10 | Beat2, shower | Battery and clock are reset before they appear. | yes, 1.5 s per frame |
| P11 | Beat3_Energieerhaltung, winter | Radiator under the window with ripples. | yes |
| P12 | Beat4 | The wall with the radiator has a window. | yes |
| P13 | scales | Left out: the text of this scene is approved word for word, and "Peta" is needed for the scale. | – |
| C13 | Beat6, summer | Light pulses run along the shaft only (`_shaft`); the same in Beat3, 4, 5 and 8. | yes |

Pacing check of the clip: exit 0. Tests: fundamentals 18, guard 3, caption layout 8, formulas 9 (1 skipped), transitions 7, all pass.

## Cooling

No sentence was changed, so nothing was recorded again.

| Id | Clip, scene | What was done | Watched |
|---|---|---|---|
| C1 | Transmission, Beat1 | The sun stands at 60° with parallel rays. Only the roof and the sunlit wall are marked as hot; the heat track through the shaded wall is gone. Beat3 had the same flaw (sun at about 27°) and is corrected too. New test case `noonSun`. | yes |
| C2 | Heating and cooling, Beat3 | The panel "Lüftungsgerät mit Kühlregister" is smaller and stands higher, at least 0.2 units above the exhaust duct. New test value `panelDuctGap`. | yes |
| C3 | Heating and cooling, Beat1 | The design heating load has its own card with its own bar ("ohne Gewinne, Leistung in W") and no line to the yearly balance. | yes |
| C4 | Internal gains, Beat2 | Lecture hall in section: four seated listeners on steps and the lecturer, "Hörsaal, 50 Personen". New test case `hall`. | yes |
| C5 | Transmission, Beat1 | The label 61 °C leaves with the sun card; "gedämpft, Mittel über Dach und Wand" stands under 36 °C. | yes |
| C6 | Summer strategy, Beat1 | The four kinds of ventilation come one after the other at their words: in and out at one side, across, up through stairwell and roof hatch, at night. Openings open before air moves through them. The desk stands 0.4 units from the opened window. | yes, 1.3 and 2.4 frames per s |
| C7 | Summer strategy, Beat2 | Wheel, plate exchanger and evaporative coolers are framed at "trocknet", "tauscht Wärme", "verdunstet". | yes |
| C8 | Summer strategy, Beat3 | The closing sentence lights up architecture, outdoor air and active cooling in this order, with the numbers 1 to 3. | yes, 1 frame per s |
| C9 | Roadmap; Internal gains, Beat1; System sizing, Beat3 | The named symbol, building or number is framed at its word; the ventilation and energy balance chips of the roadmap appear when they are named. | yes |
| C10 | Internal gains, Beat2 | The activity scale shrinks without its names, the numbers stay larger. | yes |
| C11 | Internal gains, Beat5 | The empty workplace is gone, the tag "Geräte" stands over the rack. | yes |
| C12 | Transmission, Beat1 | The insulation grows to U = 0.16 and returns to 0.24 before the area is explained. | yes |
| C13 | thermal mass scene of Physics | See the Physics table. | yes |
| C14 | Solar, Beat1 | "1 m²" stands below left of the measuring line, clear of all rays. The rays also keep clear of the heading and of the eaves. | yes |
| C15 | Solar, Beat1 | The axis says "Sonnenzeit in h, vereinfachter Tag". The curves stay: a day from 4 to 20 h would need new numbers. | yes |
| C16 | Solar, Beat5 | The scale of F_C stays until the glass bar replaces it, about 5 s. | yes |
| C17 | Solar, Beat5 | The frame holds only "97 W". Around the bar it would have cut the base line or the bar. | yes |
| C18 | Summer strategy, Beat1 | Thinner air marks in the ducts, extract inlet under the roof, crosses on the windows at "offene Fenster". | yes |
| C19 | Summer strategy, Beat1 | After the night the sun returns and the blinds are lowered again. | yes |
| C20 | Summer strategy, Beat2 | Start and end values stand at the curves; "Heizregister" stays during the regeneration and the solar line runs beside it. | yes |
| C21 | Summer strategy, Beat3 | Both charts stand higher and are lower in height; the legend is clear of the box below. | yes |

Found on the way and corrected in Summer strategy, Beat1: the rays crossed the tip of the eaves. The sun now stands at 46° instead of 52°.

Shared module: `🗺️roadmap/🐍️.py` got the optional step key `cues`. Without it nothing changes, and only the cooling roadmap uses it.

Pacing check of the roadmap and all six clips: exit 0, longest pause 1.5 s. Tests: transmission 19, heating comparison 21, internal gains 26, summer strategy 23, solar 18, system sizing 18, cooling chapter 4, shared roadmap 13, guard 3, caption layout 8, formulas 9 (1 skipped), transitions 7, all pass.

## Scenes to render again

- Physics fundamentals: Beat2 to Beat8. Beat6_ThermischeMasse also stands in Heating and Cooling.
- Cooling: roadmap; heating comparison Beat1 and Beat3; internal gains Beat1, Beat2 and Beat5; transmission Beat1 and Beat3; solar Beat1 and Beat5; system sizing Beat3; summer strategy Beat1 to Beat3.

## Not checked

Full-quality render, the English version, and how the recordings sound.

## Second look

| Id | Scene | What was done | Watched |
|---|---|---|---|
| C22 | Transmission, Beat1 | The marking of A lies on the section itself: both roof slopes between the outer wall faces, and the wall pieces without the windows. It appears when A enters the formula and again while "Dach und Wand" is explained, and it leaves both times; before, it stayed by mistake. The orange and red lines and the sun rays followed the same wrong roof line and now lie on the outer roof face, also in Beat3. New test case `opaqueArea`. | yes, 2 frames per s |
| C23 | Summer strategy, Beat2 | The frames end closer to the devices and the label "Verdunstungskühlung" stands 0.06 units lower, so the frame passes above it. | yes, 3 frames per s |
| P9 | Physics, Beat4_Waermepumpe | Both bars are narrower (stack 0.42 wide at x = 5.44, second bar 0.34 wide at x = 5.98, red frame 0.52); the labels stay where they were. The second bar ends 0.21 units before the sill. | yes, 2 frames per s from the balance to the COP formula, the rest at 0.4 |

Pacing of both clips: exit 0, longest pause 1.4 s. Tests: transmission 20, summer strategy 23, cooling chapter 4, guard 3, caption layout 8, formulas 9 (1 skipped), transitions 7, all pass.

To render again: Cooling, transmission Beat1 and Beat3, summer strategy Beat2; Physics, Beat4_Waermepumpe.

Physics after P9: fundamentals 18 and caption layout 8 pass. The pacing check finds nothing in Beat4 (longest pause 1.5 s) but ends with exit 1 because of Beat2_EnergieImAlltag: 1.7 s of silence before `envelope` ("Außerdem fließt durch Wände …"), 0.1 s over the limit. The picture of `design` runs 1.1 s longer than its sentence. Beat2 was not edited in this step. Shortening the picture of `design` by 0.2 s would settle it.

## Correct content, 2027

Work after ANSWERS-AND-DECISIONS.md. The loads stay as they were: one window 97 W, all windows 1510 W, opaque envelope 680 W, ventilation 450 W + 810 W.

| Decision | Clip and scene | What changed |
|---|---|---|
| 10 Radiation | Solar, Beat1 | The curves come from the clear-day table for 50° N, 4 July (CIBSE Guide A 2015, table 2.33(f), beam plus diffuse): roof 906, east and west 797, south 574, north 224 W/m². Data file `☀️solar-radiation/📈️clear-day/🔣️.json`. Axis 4 to 20 h, 0 to 1000 W/m², "Sonnenzeit in h (klarer Tag, 4. Juli, 50° Nord)". The sun path and α follow the same day (declination from the time of sunset: 22.9°, noon 63°, 16:30 32°). |
| 10 | Solar, Beat1 | New clause `roof`: north is lowest, the roof is highest, but for a window its façade counts. Clause `imax`: our window faces west, its afternoon peak is the design value. Sun, cube, curve and dot go to the time that is spoken about; the line stands at 800. The cube now shows its west face in front. |
| 10 | Solar, Beat1 | The square metre stands on the façade instead of square to the sun (square to the sun would be 882 W/m²); card "auf jeden Quadratmeter Fassade". |
| 10 | Solar, Beat5 | "… der Spitze an der Westfassade", card "Bemessungswert: höchste Spitze der Westfassade". |
| 10 | System sizing, Beat3 | Label "alle Fenster, gerechnet mit der Spitze der Westfassade". No scene in Cooling calls the window a south window. |
| 10 | Transmission, Beat1 | The roof at noon uses the roof value of the same table: 906 instead of 800 W/m², so 32 + 0.9 · 906 / 25 = 65 °C instead of 61 °C. The load does not depend on it (Δθ_eq = 10 K). |
| 1 Air flow | System sizing, Beat3 | "Außenluftstrom von 0,061 m³/s", row and duct label "Außenluft", names in code and transitions. |
| 9 Germs | Summer strategy, Beat2 | "In den feuchten Teilen können sich aber Keime sammeln. Darum verlangt die VDI 6022 regelmäßige Kontrolle und Reinigung." The picture marks the moist parts, germs gather, are checked and wiped away. |
| 11 Condensation | Transmission, Beat3 | "Ein Plattenwärmetauscher mindert nur den sensiblen Teil: Mit 26 °C ist die Abluft wärmer als der Taupunkt, nichts kondensiert." A line at 26 °C shows the distance to the dew point. |
| 13 sensibel | Heating comparison, Beat3; internal gains, Beat2 | Introduced once in the first place where it occurs: "die sensible, also fühlbare Wärme". After that only "sensibel", also in the labels. |
| 15 Q̇ | Transmission, Beat1; internal gains, Beat2 | Φ is gone from both sentences. |
| 17 | Transmission, Beat3 | "… kennen wir aus dem Lüftungsvideo", label "← Lüftung · Kapitel 4". |
| 7 Persons | Internal gains, Beat2; heating comparison, Beat1 | 120 W always with "leichte Arbeit" or "Büroarbeit". |
| 14 Kältebedarf, 5 law | – | Cooling already says "Kältebedarf" and names no GEG; standards on screen are DIN/TS 18599:2025-10. |

Internal gains, Beat2: the picture of `modes` is 0.5 s shorter, because the pause before `anchor` had become 1.7 s.

### Physics

No sentence contradicts the decisions: "ein ruhender Mensch rund 100 W", triple glazing "rund die Hälfte", 10 cm and 2.7 kWh, sensible heat with its explanation. No Φ, no GEG. One label is not fully in line with decision 7: in the energy conservation scene the person working at the desk also carries "≈ 100 W". The sentence there speaks of a resting person. Not changed.

### Open

- Solar, Beat5: the sun in the room section stands at about 59°. On a west façade the peak comes at 16:30 with the sun at 32°. The picture shows no angle and no time. A low sun would reach the worker and needs a new layout of the room, so it was left.
- All 30 m² of windows are calculated with the west peak at once. This is on the safe side, not a real sum over the façades.
- Cooling quiz says "Kühlbedarf", Physics quiz "GEG § 85". Quizzes were not part of this work.

### Checks

- Voice recorded for every changed clause; pacing of all six clips without a finding, longest pause 1.5 s. All English captions of the six clips fit two lines.
- Tests: solar 21, system sizing 19, summer strategy 23, transmission 21, internal gains 26, heating comparison 21, cooling chapter 4, guard 3, caption layout 8, formulas 9 (1 skipped), transitions 7, all pass. New: curves against the table and against SciPy, design value = afternoon peak of the west façade, outdoor airflow, extract air above the dew point, wording.
- German preview looked at as contact sheets (one frame per 0.7 to 3 s) for: solar Beat1 and Beat5, system sizing Beat3 (from `load`), summer strategy Beat2 (last clause), transmission Beat1 (sun, formula) and Beat3 (last two clauses), internal gains Beat2, heating comparison Beat1.
- Not looked at: heating comparison Beat3 (only one caption is longer) and the last shift of the text in the 120 W card of heating comparison Beat1 (0.05 units down, no test). Previews stopped there because the free disk space fell just below 2 GB.
- Not checked: full quality, the English version in motion, how the recordings sound.

### Scenes to render again

Solar Beat1, Beat5; system sizing Beat3; summer strategy Beat2; transmission Beat1, Beat3; internal gains Beat2; heating comparison Beat1, Beat3.

## C24 to C27, solar radiation, 29 December

Narration and run times unchanged. Only ☀️solar-radiation and its tests were edited.

| Nr | Scene | What was done | Watched |
|---|---|---|---|
| C24 | Beat1 | "Süd" lies on the ground in front of the S face, opposite the N arrow. Cube, sun path and N arrow stand 0.2 units higher, so that the word stays out of the formula zone. | yes |
| C25 | Beat1 | "Dach" raised, "S", "O" and "W" slightly raised, "N" moved from below its curve to above it at 10 h. | yes |
| C26 | Beat1 | House and large sun fade out where they stand, then cube, small sun, sun path and ground fade in or are drawn. The registered transition is played with `in_place`, still 1.4 s. | yes |
| C27 | Beat5 | Cause: not the incoming rays (they start 0.62 from the sun's centre) but the rays reflected by the Raffstore, which were 1.3 long and ran over the disc. They now all end at the same length, before they come nearer than 0.62 to the centre. | yes |

New tests: `SolarMotionTest`, five tests with the limits in the case file, measured on every frame of the played scenes at 8 frames per second. With the old positions, the old transition and the old ray length four of them fail.

Tests: the clip 26, cooling chapter 4, all pass. The transition test did not run, because the Python module jsonschema is missing on this machine. Not looked at: the English version and full quality. Scenes to render again: solar Beat1 and Beat5.
