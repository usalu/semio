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
