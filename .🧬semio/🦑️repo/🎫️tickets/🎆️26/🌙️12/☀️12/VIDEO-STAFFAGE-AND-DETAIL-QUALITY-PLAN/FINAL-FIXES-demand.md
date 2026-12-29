# Final fixes, Energy Balance

Findings E1 to E23 of FINAL-REVIEW.md, section 4. All changed passages were rendered in preview with the recorded voice timing and looked at again.

| No | Scene | What was done | Watched |
|---|---|---|---|
| E1 | Heating clip `AnlagenVerluste` | Done elsewhere, not touched. Same label in our own `Beat2_UebergabeVerteilungSpeicherung`: "unbeheizter Keller" stood 0.07 u from the wall; now 0.2 u free to the wall and to the storage tank. | yes |
| E2 | recap `Beat2_Verlustseite`, `lueftung` | Sentence now names the ventilation heat loss Q_V, not the load. German recorded again. | yes |
| E3 | recap `Beat3_Gewinnseite`, `fs` | A neighbouring building appears at "Nachbargebäude" and takes the lowest ray of the lower window on its roof. The overhangs were already there, their line is now stronger. The light patch on the lower floor lies where the remaining ray lands. | yes |
| E4 | regulations `Beat2_Monatsbilanz`, `Beat3_Klimadaten` | Sun, rays and I_s follow the month: about 20° in December, 22° in January, 56° in June. Rays end on the floor. For "In der Heizperiode" the sun stays low. Rays stay visible in winter. The intro of Beat 3 keeps the high sun, because the thermometer stands where the low sun would be. | yes |
| E5 | certificate `Beat2_DieSkala`, `wp_umwelt` | Sentence now says that the 69 are net, after the system losses. German recorded again, label comes at its word. | yes |
| E6 | practice `Beat3_SerienAbschluss` | Electricity bars white instead of yellow, "Strom" added to the legend when the heat pump arrives. | yes |
| E7 | roadmap | Left out: the cards and their pictures are drawn by the shared `RoadmapScene`. | - |
| E8 | recap `Beat2_Verlustseite`, `wb_wert` | At "Ohne Nachweis" a paler part of the gauge grows to the double value, with "ohne Nachweis 0,10". The value is the one of the Heating video. The stack still uses 0,05. | yes |
| E9 | recap `Beat2_Verlustseite`, `dichte` | 1,27 appears beside 1,2 at its word and is crossed out at "Die Norm rechnet aber". | yes |
| E10 | recap `Beat3_Gewinnseite` | A_N, and also t, appear only when they start to count. | yes |
| E11 | regulations `Beat2_Monatsbilanz`, `intro` | The twelve month columns light up one after the other until "Dezember". | yes |
| E12 | demand-power `Beat1_LeistungUndEnergie` | Both cards come with the first sentence and their curves are drawn; name and symbol follow at their words. | yes |
| E13 | demand-power `Beat1`, `Beat3_Jahresdauerlinie` | Beat 1: the number appears before the point moves and follows it. Beat 3: t_VL counts together with a line that grows along the base of the rectangle. The peak value no longer blinks there. | yes |
| E14 | demand-power `Beat1` | "Q̇ = 3,4 kW" removed. | yes |
| E15 | demand-power `Beat2_Normheizlast` | The design-day line leaves completely; the milder day shows Q̇ without H. | yes |
| E16 | system-losses `Beat2` | Label 0.2 u to the left. | yes |
| E17 | primary-energy `Beat1_DreiBilanzgrenzen` | Four-line block removed. The source line still names DIN/TS 18599-1. | yes |
| E18 | primary-energy `Beat3_Rechenbeispiel` | The strip is outlined and "5" stands beside it; it leaves with the next sentence. | yes |
| E19 | certificate `Beat1_BedarfVsVerbrauch` | Both people stand left and look right at the sheet; the lines cross nobody. | yes |
| E20 | primary-energy `Beat4_Referenzgebaeude` | More space after H_T. | yes |
| E21 | primary-energy `Beat4` | Gauge and number run together, at the word "65-Prozent". | yes |
| E22 | certificate `Beat3_PflichtangabenUndFolgen` | The cross now crosses out the arrow to the better house. | yes |
| E23 | practice `Beat3` | Same space before and after "=" and "≈" in all four formulas. | yes |

## Changed sentences

| Scene, clause | German | English |
|---|---|---|
| recap Beat2 `lueftung` | Den zweiten Strom trägt die Luft hinaus, den Lüftungswärmeverlust $Q_V$. Aufgebaut haben wir ihn schon im Lüftungsvideo. | The second flow is carried out by the air, the ventilation heat loss $Q_V$. We already built it up in the ventilation video. |
| certificate Beat2 `wp_umwelt` | Dazu kommt am Zähler vorbei noch Umweltwärme. Abzüglich der Anlagenverluste sind das netto $69\,\mathrm{kWh/(m^2\,a)}$. | Ambient heat is added as well, bypassing the meter. After deducting the system losses, that is a net $69\,\mathrm{kWh/(m^2\,a)}$. |

## Checks

- Pacing on all changed clips: longest pause 1.5 s, spoken share 83 to 91 %, no clause cut off.
- All 34 demand test files pass, also caption layout, narration guard and spoken formulas (one skipped as before).
- New test recap `🏘️neighbour-shade`; regulations `☀️sun` now also checks the height of sun and rays over the year.
- Chapter pictures 02, 03, 05 and 06 were drawn at their declared animation number: all filled, `🎬️clip/🔣️.json` unchanged. 01, 04 and 07 lie in scenes that did not change.

## Scenes to render again

- recap: Beat2_Verlustseite, Beat3_Gewinnseite
- regulations: Beat2_Monatsbilanz, Beat3_Klimadaten
- demand-power: Beat1_LeistungUndEnergie, Beat2_Normheizlast, Beat3_Jahresdauerlinie
- system-losses: Beat2_UebergabeVerteilungSpeicherung
- primary-energy: Beat1_DreiBilanzgrenzen, Beat3_Rechenbeispiel, Beat4_Referenzgebaeude
- certificate: Beat1_BedarfVsVerbrauch, Beat2_DieSkala, Beat3_PflichtangabenUndFolgen
- practice: Beat3_SerienAbschluss

## Second look (E24)

- Cause: `Create` traces the filled roof outline. While only a part is traced, the open shape closes itself and stands as a filled triangle for one to three frames.
- Fix: the house fades in with `FadeIn`, same duration, same number of animations.
- A scan of all 72737 frames of the finished video found six such places, the two reported ones and four more with the same cause: 00:59 recap Beat1_Bilanzgrenze, 28:10 primary-energy Beat3_Rechenbeispiel, 29:58 primary-energy Beat4_Referenzgebaeude, 31:36 certificate Beat1_BedarfVsVerbrauch, 35:19 practice Beat1_BerechnungVsAbrechnung, 40:14 practice Beat3_SerienAbschluss. All six are fixed and have to be rendered again.
- The same scan of the Heating video found none.
- Other scenes still draw a house with `Create`. There the triangle did not fall on a frame. It can appear there if their timing or frame rate changes.
