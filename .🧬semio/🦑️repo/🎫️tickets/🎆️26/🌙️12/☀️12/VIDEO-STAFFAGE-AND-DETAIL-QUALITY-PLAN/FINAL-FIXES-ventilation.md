# Final fixes: Ventilation (findings V1 to V33 of FINAL-REVIEW.md)

Only files in `🌬️ventilation/🎬️clip` were changed. No shared module was touched.

## Handoff
- **V1 fixed.** The known house stands on the left for the whole scene, the table on the right. Every quantity happens on the house while it is named, then its value flies into its card: V fills both storeys, n renews half the volume while a clock runs one hour, V̇ counts at the open windows, one cubic metre is taken out of the room for ρ and warmed by 1 K for c_Luft, Δθ and Δx come from the winter day and the summer day, 1 kg of vapour condenses for r, the recovery unit appears for η. Winter and summer results count one after the other at their words. Shortened: intro, r, convention. All numbers and formulas kept. Scene 150 s with voice, 91 % spoken.
- **V3 fixed.** `_recovery_unit` puts the unit of the mechanical chapter (cast `ventilation-mechanical-mvhr`) under the ridge with ducts to both storeys. In Handoff 2 the windows close and it runs at "Gewinnen wir Wärme zurück" and again at "Kälterückgewinnung"; the windows open again for summer. Also used in Handoff 1 for η.
- **V16 fixed.** Card and formula carry the same symbol r and the word Verdampfungswärme.
- **V17 fixed.** "= q_v,R" stands beside V̇ and that symbol is what enters the latent formula.
- **V22 fixed.** Sun in summer, moon and cool air in (blue), warm air out during night ventilation.

## Heat flow
- **V2 fixed.** Houses, instruments and rows of scenes 2 and 3 raised by 0.2 to 0.28 u.
- **V4 fixed.** Frame around both parts of the summer bar with "Q_V = 1260 W" at "Zusammen".
- **V8 fixed.** Two steps: ρ·c_p = 1206 J/(m³K), then c_Luft = 1206/3600 Wh/(m³K) ≈ 0.34, with "1 Wh = 3600 J" beside it.
- **V9 fixed.** Text: "Wärme, die so die Lufttemperatur ändert, heißt sensibel. Im Winter trägt die Abluft sie hinaus, im Sommer bringt die Zuluft sie herein." (German and English).
- **V10 fixed.** In summer the outdoor thermometer turns red, the indoor one turquoise.
- **V19 fixed.** The house with its open windows stands beside "V̇·c_Luft ≈ 75 W/K"; at "Mit jedem Kelvin" 75 W are added per kelvin (1 to 4 K). In "variiert" both results are framed. The second display of the c_Luft fraction was removed; it is explained half a minute earlier.

## Need
- **V5 fixed.** The bar shows humidity only. Under the people stands "Q_i,lat = 1 · 30 W = 30 W", then "4 · 30 W = 120 W"; it leaves when the windows open.
- **V6 fixed.** The bar starts at 420 ppm (outdoor air) and rises from there.

## Volume
- **V7 fixed.** Walls, floors and roof go from yellow directly to grey, each at its word.
- **V21 fixed.** Two pupils with space between them; the person stands beside the operating table and faces it. Air paths in classroom, kitchen and operating theatre pass beside heads and lamp.
- Formula panels of scenes 1 and 2 stand 0.1 u lower, with clear space to the house and to the subtitle.
- **V31 fixed** (also Natural and Mechanical): people without the grey air trails.

## Natural
- **V11 fixed.** Floor width with "4 m · 5 m = 20 m²", height arrow 2.5 m, V = 50 m³, 20 °C inside and 0 °C outside appear at their words. On the left, reheating and "340 Wh" now come with their sentence instead of 3 to 4 s before it.
- **V12 fixed.** Person stands between sofa and window; the air paths end in front of the person.
- **V13 fixed.** Ring on the valve and an enlarged thermostat head with 0 to 5: it turns to 0 on the left and, later, up to 5 on the right.
- **V14 fixed.** In summer bars and clocks go back to zero and run again: 5 min tilted 8 %, then the left window exchanges everything in 5 min.
- **V15 fixed.** At "Treppenhaus oder Schacht … wie ein Kamin" the higher shaft appears dashed with its cap and a rising arrow.
- **V23 fixed.** Bars moved 0.12 u left, calculation directly beside the left bar.
- **V24, V29, V30 fixed** as suggested.
- **V25 fixed.** "Volumenstrom" stands under its bar, clear of the wall and of the red crosses.
- **V27 fixed**, also for the later rings at A₁ and A₂, which had the same fault.
- Natural 1: "drosseln" and "kurz" start at the same line as "Komfort" and no longer touch the bar.

## Mechanical
- **V18 fixed.** Abluft orange (also in the formula); frames and names of the other three boxes take the colour of their air temperature and change with it.
- **V20 fixed.** One large fan runs first, then three small ones move into the three rooms; arrows show the supply and extract stream of each type.
- **V26 fixed.** Frame includes the labels; the other two types are dimmed, and the "Abluft" of the second type leaves because it would stand inside the frame.
- **V28 fixed.** −360 W and 810 W stand under their parts, 90 W above its part, and the formula ends with "= 900 W". The bar could not become longer, both bars share one scale and 2270 W already fill the width.
- **V32 fixed.** Source line at the same height as in the other clips.

## Left out
- **V33.** The space between number and unit and the position of the full stop come from the shared text setter in `🏗️authoring` and affect all five videos.

## Scenes to render again
Need 1; Volume 1, 2; Heat flow 1, 2, 3, 4; Natural 1 to 6; Mechanical 1 to 4; Handoff 1, 2. Not changed: roadmap, Need 2, Volume 3.

## Checks
- Every scene above was rendered in German preview and looked at as a contact sheet with one frame every 3 s (Handoff 1 last time every 6 s), and with extra frames where something moves. Scenes corrected afterwards were rendered again and looked at again at the corrected places.
- Pacing with the recorded voice: longest pause 1.5 s in all scenes above, speech 86 to 91 %, nothing cut off. Words against animations: read for the clauses that were changed.
- Layout check: Volume 1 and Volume 2 one finding each ("V" and "V = 440 m³" lie on the air fill of the house, intended). None in the other scenes. Natural 2 had one real overlap ("Q = 600 W" and "50 %"), fixed.
- Tests: transitions 7/7, numbers 5/5, architecture 30/30, volume 2/2, mechanical 1/1; narration guard 3/3, caption layout 8/8, spoken formulas 9 run, 1 skipped (`pylatexenc` is not installed here).
- 173 captions of all 22 scenes: at most two lines in German and English.
- One test changed because V12 made it wrong: `test_natural_rooms_hold_a_standing_person…` had the person in front of the sofa and the cold air ending 1.2 u inside. It now requires the sofa entirely beside the person and reads the reach of the air (1.0 u) from the paths of the scene; the required gap is 0.1 u instead of 0.3 u (measured 0.16 u).

## Not checked
- Nobody listened to the recordings. English pictures and final quality were not rendered.

## Second look
- **V7 fixed (Volume 1).** The last fade is gone: walls, slabs and roof stay in the grey they reach at their word, nothing turns white again. The eave tips outside the counted outline turn grey together with the roof. Unused `_dim` removed.
- **V9 fixed (Heat flow 2).** At "im Sommer bringt die Zuluft sie herein" the label, ground and air change to the example summer day; with "Treiber ist die Temperaturdifferenz" the winter day comes back, before the sentence names it. Text and recording unchanged.
- **V34 fixed (Handoff 1).** A value fades out where it stands, comes back in the free lane under the cards, runs below its card and gives way to the value in it. It no longer crosses roof, wall, formula or card frame. The pairs "20/6 K" and "4,3/4,5 g/kg" exist only in the lane. "0,5 h⁻¹" is first shown for half a second in the house. Table heads 0.05 u lower, so that the lane is free there too.
- **V35 fixed (Handoff 1).** The house changes season five times instead of about twelve: to winter and then summer for Δθ, to winter for the sensible flow, to summer for Δx, to winter for η. For all results only the column "Winter" or "Sommer" lights up at its word.
- **V36 fixed (Handoff 2).** Sun and moon 0.22 u higher, clear of the outdoor air duct.

Scenes to render again after the second look: Volume 1 `Beat1_Innenvolumen`, Heat flow 2 `Beat2_SensibleWaerme`, Handoff 1 `Beat1_Zusammenfassung`, Handoff 2 `Beat2_UebergabeHeizungKuehlung`.

Checks after the second look: the four scenes rendered in German preview and looked at; the end of the roof fade (V7) and all nine flights (V34) with 6 frames per second. Longest pause 1.4 s, speech 89 to 91 %. Layout check: only the intended "V" on the air fill in Volume 1. Tests: transitions 7/7, numbers 5/5, architecture 30/30, volume 2/2, mechanical 1/1, narration guard 3/3, caption layout 8/8, spoken formulas 9 run, 1 skipped. No text, number, formula or test changed. Not checked: English pictures, final quality, listening.

## Correct content, 2027

Basis: `ANSWERS-AND-DECISIONS.md`. Only files under `🌬️ventilation` were changed.

**Changed**

- No. 1: Mechanical 4 `intro`, docstring and region name now say "Außenluftstrom des Hauses" for 220 m³/h (0,061 m³/s). 120 m³/h stays the hygiene demand of four people. README likewise.
- No. 11: Mechanical 2 `latent` says that the exchanger transfers only sensible heat and no moisture; 810 W in summer and 770 W in winter remain.
- No. 13: "sensible, also fühlbare Wärme" is introduced once, in Heat flow 2; after that "sensibel" in Mechanical 2, in ten clauses of the Handoff, in README and in the quiz.
- No. 14: "Kältebedarf" in the quiz. No. 15: no Φ in the README.
- Law: Volume 1 `ratio` now names DIN TS 18599 Teil 1 as the source of 0,76 and the GModG only as referring to it.
- Pictures moved to their changed words in Heat flow 2, Mechanical 2 and Mechanical 4.

**Already correct:** No. 7 (no total heat of 100 W or 120 W per person occurs; 30 W is the latent part of a resting person, 4 × 30 = 120 W), No. 17 and 18, no GEG, no primary energy factors.

**Render again:** `Beat1_Innenvolumen` (Volume), `Beat2_SensibleWaerme` (Heat flow), `Beat2_Waermerueckgewinnung` and `Beat4_Kanalquerschnitt` (Mechanical), `Beat1_Zusammenfassung` and `Beat2_UebergabeHeizungKuehlung` (Handoff).

**Checks**

- New test `🧪️architecture/🐍️terms.py` with `🔣️.terms.json`, written first: 12 failures before the edits, 5/5 afterwards.
- Run individually: transitions 7/7, numbers 5/5, architecture 30/30, mechanical 1/1, volume 2/2, narration guard 3/3, caption layout 8/8, tex 9 run of which 1 skipped (pylatexenc missing).
- Pacing with voice: Heat flow 2 72 s, Volume 1 69 s, Mechanical 2 91 s, Mechanical 4 66 s, Handoff 1 150 s, Handoff 2 74 s; longest pause 1.5 s.
- Low-quality German previews with the real voice timing: changed passages looked at, captions two lines at most, no overlaps. Layout checker reports only the intended "V" on the air fill in Volume 1.

**Sources for the law check:** current act https://www.gesetze-im-internet.de/geg/BJNR172810020.html and the amending act BGBl. 2026 I Nr. 226. Neither contains a flat 0,76 for the air volume. Annex 1 (2027) names a use-related minimum outdoor air change of 0,5 1/h.

**Open**

- The text of DIN/TS 18599-1 was not available. The 0,76 (up to three full storeys) is backed only by Baunetz Wissen, https://www.baunetzwissen.de/glossar/b/beheiztes-luftvolumen-664154, which dates from the EnEV.
- In winter the extract air cools to about 4 °C in the exchanger, so some of its moisture could condense. The video keeps "770 W latent" as a simplification; decision No. 11 covers only summer.

**Not checked:** nobody listened to the new recordings; no English pictures and no full quality; Heat flow 2 and Mechanical 4 beyond the changed beginning; the whole-app quiz test was not run, the quiz file was only checked as valid JSON.
