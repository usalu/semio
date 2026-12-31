# Narration of the cooling video

One connected lecture in German and English, following `NARRATION-BRIEF.md`. The shares are measured with the offline German voice on the recorded clauses, not on a rendered video with sound. "Longest pause" is the longest silence between two sentences. The old values were not measured.

Status: finished. Text, recordings, picture timing, pacing, previews and tests are done. The changes after the final review are in FINAL-FIXES-physics-cooling.md.

| Clip | Scene | length | spoken | longest pause |
|---|---|---|---|---|
| Roadmap | 1 | 48 s | 87 % | 0.7 s |
| Heating comparison | 1 Winter gains | 34 s | 89 % | 0.7 s |
| Heating comparison | 2 Summer overheating | 25 s | 85 % | 0.7 s |
| Heating comparison | 3 Cooling system | 68 s | 88 % | 1.5 s |
| Internal gains | 1 Office room | 27 s | 86 % | 0.7 s |
| Internal gains | 2 People | 68 s | 85 % | 1.5 s |
| Internal gains | 3 Devices and light | 59 s | 84 % | 1.5 s |
| Internal gains | 4 Sum of loads | 53 s | 86 % | 1.4 s |
| Internal gains | 5 Lowering the load | 37 s | 88 % | 1.2 s |
| Transmission, humidity | 1 Opaque walls | 52 s | 86 % | 1.2 s |
| Transmission, humidity | 3 Ventilation load | 62 s | 91 % | 1.2 s |
| Solar radiation | 1 Irradiance | 40 s | 88 % | 1.2 s |
| Solar radiation | 5 Solar cooling load | 49 s | 84 % | 1.2 s |
| System sizing | 2 Volume flow equation | 46 s | 87 % | 1.2 s |
| System sizing | 3 Isolating the airflow | 88 s | 88 % | 1.5 s |
| Summer strategy | 1 Load first | 43 s | 86 % | 1.2 s |
| Summer strategy | 2 Sorption cooling | 48 s | 88 % | 1.3 s |
| Summer strategy | 3 Comfort strategy | 47 s | 86 % | 1.2 s |

## Text

- No facts, numbers or formulas changed. Standards are read as "DIN EN 12831 Teil 1"; there is no slash and no minus sign in the prose.
- System sizing, scene 3, `load`: the sentence now ends "Nach Glasanteil, Sonnenschutz und Verglasung liefern 30 m² noch rund 1510 W.", because the voice reads a unit after "von" without the dative ending.

- Wording pinned by the professor's feedback is kept: "Δθ = 6 K" is named and spoken in transmission scene 3, "die Maßnahmen aus dem Lüftungsvideo" in summer strategy scene 1, "residential and non-residential" and "Loads of electrical devices" in the English internal gains.

## Picture timing changed

Each clip has the helper `_until(scene, second)` (keeps the picture until this second of the running sentence); the clips with formulas also have `_speak_formula`, which shows the parts of a formula with their words.

- Heating comparison: used share, design load, excess heat, heat trap, arrow of the cooling load, coil values, condensate, shading and thermal mass with their words; the four loads of the sum grow one by one. The panel of the ventilation unit is gone before the sun appears. The free rays really leave the picture when they turn into the stopped rays.
- Internal gains: heat of people and devices ripples while "erzeugen Personen und Geräte schon Wärme" is spoken; radiation, convection and breath with their word; sensible part, then latent part; activities and their watts singly; formulas for people, devices and light term by term; usage factor of the three rooms one by one; light first, then devices; the saving and the three measures with their words.
- Transmission and humidity: formula by words, U, solar-air difference, Q_T; 680 W, 6 K, 450 W and 810 W, the sum, exchanger, dew point and the window chips by words.
- Solar radiation: 1 m² and 800 W/m² with "Bestrahlungsstärke"; the sun walks while "von Ost über Süd nach West" is spoken; peak and design value by words; A, F_F, F_C, g and I each with its bar.
- System sizing: formula and rearranged formula by words; 24000 W falls to 1510 W factor by factor; the two duct sizes after the velocity.
- Summer strategy: envelope, shading, falling load, night ventilation, ducts and cooler in the order of the sentence. Air only flows once its duct or cooler is there. Sorption cycle station by station; decision tree branch by branch.
- Two direct transforms of rays into stopped rays are replaced by transitions in the document (`shading.rays-to-blinds` in heating comparison and summer strategy).

## Open

Questions for the author. All five were answered on 29 December 2026 in ANSWERS-AND-DECISIONS.md and are built in, see "Correct content, 2027" in FINAL-FIXES-physics-cooling.md:

- C18: the caption says Φ for the heat flow of the people, the formula Q̇. Which symbol?
- C29: transmission scene 3 says that condensation at the dew point also exchanges latent heat. With extract air of 26 °C the outdoor air never gets down to its dew point of 20.3 °C, so nothing condenses in this example.
- C30: transmission scene 3 says that window, cross and night ventilation "folgen dazu in Kapitel 4". This is the chapter of the earlier ventilation video. Is "folgen" meant?
- C31: 800 W/m² is the highest peak (roof). A south façade has about 470 W/m², east and west about 616 W/m²; the design load would be clearly smaller. Keep 800?
- C37: "Sie mutieren, und bevorzugt überleben die schädlichen" (germs in sorption cooling) is scientifically doubtful. Keep it?

Wishes for shared modules (not changed):

- `_until` and `_speak_formula` stand in every clip and belong into the shared narration module;
- the voice does not decline units ("von 30 Quadratmeter");
- `stage.transition` leaves lines in the picture that were added one by one; the clips add the group to the scene first.

## Checks

- Pacing of the roadmap and all 17 scenes in the final German text: no sentence cut off, no pause over 1.6 s. Two-line fit of all clips checked in both languages; afterwards only three English captions changed (two in internal gains, one in heating comparison) and were not measured again.
- Previews of all scenes with moved pictures looked at as contact sheets (one frame per 1 to 1.8 s). The last changes looked at: heating comparison 3, internal gains 1, summer strategy 1, transmission 3. Summer strategy 1 was looked at before "die Maßnahmen aus dem Lüftungsvideo" replaced "aus Kapitel 4 der Lüftung"; its picture did not change.

| Test | State |
|---|---|
| Heating comparison | 21 OK |
| Summer strategy | 23 OK |
| Cooling chapter | 4 OK |
| Narration guard, caption layout, spoken formulas | 3, 8 and 9 OK (1 skipped) |
| Roadmap | the cooling roadmap has no test of its own; shared roadmap 13 OK |
| Transmission and humidity | 19 OK |
| Solar radiation | 18 OK |
| System sizing | 18 OK |
| Internal gains | 26 OK |
| Transition guard | 7 OK |

## Not checked

- Nobody listened to the recordings; sync is measured from the recordings, not heard.
- The timing of the English version and the full-quality render.
