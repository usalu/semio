# 🔎 Full-Pass Review: Physical Fundamentals, Cooling, Energy Balance

Independent viewing of the three German 1080p30 renders in `videos/final/de/speaker/rendered/`. No source, test or video file was changed; the makers' logs were not read.

"c1" to "c18" are the standing corrections in `FULL-PASS-BRIEF.md` section 1. "Q1" to "Q5" are the questions: Q1 overlap, cut-off or broken text, Q2 the 18 corrections, Q3 picture against caption, order and stillness, Q4 physics, numbers, units, Q5 drawing quality.

| Video | must fix | should fix | minor | total |
|---|---|---|---|---|
| Physical Fundamentals | 4 | 15 | 10 | 29 |
| Cooling | 13 | 25 | 12 | 50 |
| Energy Balance | 10 | 63 | 16 | 89 |

## How it was checked

- All three videos in full as contact sheets, 1 frame per 2 s, 12 frames of 640 px per sheet: Physical Fundamentals 47 sheets (0:00-18:27), Cooling 46 sheets (0:00-18:20), Energy Balance 108 sheets (0:00-42:50).
- Still stretches were measured with a freeze detection on the picture above the caption (tiny ripples may still move): Physical Fundamentals has 37 stretches of 6 s or more, the longest 12 s at 15:25; Cooling 20, the longest 10 s at 5:00 and 14:41; Energy Balance 68, the longest 10 s at 14:58.
- Suspicious moments at 4 frames per second or as crops from the 1080p picture. Overlaps shorter than 2 s that do not appear on a sheet can be missing from the list.
- Greek letters: same font and on the text line wherever they were looked at; no floating ones found.
- c13 was rated "must fix" where one source in the picture ripples and an equal or neighbouring source does not; scenes where all people are without ripples are "should fix".
- Not checked: sound and speech against the picture, and the legal statements (GModG, status 2026-07-29, § 71, § 60c), which need a check against the text of the law.
- Frames of the must-fix findings: `~/Desktop/semio-screenshots/full-pass/review/<video>-<mmss>.jpg`.

## Physical Fundamentals (`🧲️physics`)

Good: roadmap order, Beat3_Energieerhaltung and Beat6_ThermischeMasse (apart from the rows below) and Beat8_Zusammenfassung are clear and calm.

| # | Time | Clip and scene class | What is wrong | Concerns | Severity | Remedy |
|---|---|---|---|---|---|---|
| P1 | 3:21-3:23 | fundamentals Beat1_Leistung | Counter "Qh = 15000 kWh" and "Heizwärmebedarf Qh ≈ 15000 kWh/a" cross-fade on the same line, unreadable for about 0.6 s | c14, c15 | must fix | Fade the counter out first, or transform one into the other |
| P2 | 9:12-9:20 and 9:32-9:52 | fundamentals Beat4_Waermepumpe | "Außenluft 0 °C" gives COP 4 (QE = 1 kWh); 20 s later the thermometer at 0 °C gives COP ≈ 3,0 and QE = 1,33 kWh | Q4 numbers | must fix | Label the first state about 10 °C, or shift the curve so that 0 °C gives 4 |
| P3 | 12:33-12:55 | fundamentals Beat5_Strahlung | Blind inside: the two upper sun rays end in the solid lintel and ceiling, the reflected rays leave through the ceiling slab and wall | c17, Q4 | must fix | Clip all rays to the glass opening |
| P4 | 16:46-17:20 | fundamentals Beat7_SensibelLatent | "θsi ≈ 1 °C < θTau ≈ 9 °C" is shown with "Isolierglas 4-16-4". That glass (U about 2,8) gives about 10 °C, no condensation; 1 °C belongs to single glazing (U about 5,8) | Q4 physics | must fix | Name it Einfachglas, or recompute θsi and the conclusion |
| P5 | 4:38-4:46 | fundamentals Beat2_EnergieImAlltag | "Q = 30kg·4,19 kJ/kgK · Δθ=28K = 3520kJ" is an equation inside an equation; the pulsing "3520kJ", "3600s", "3600kJ" touch the panel border and "=" | c14, c18 | should fix | Write "· 28 K"; pulse by colour, not by size |
| P6 | 4:29-4:34 | fundamentals Beat2_EnergieImAlltag | Thermometer climbs from 10 to 38 °C (21 °C after 1 minute) over 3 minutes although a flow heater delivers 38 °C at once | Q4 | should fix | Set 38 °C at the start, let only the energy grow |
| P7 | 5:18-5:22 | fundamentals Beat2_EnergieImAlltag | Old labels "12 Nullen" / "9 Nullen" stay at emptied ticks, "9 Nullen" stands twice | c15 | should fix | Remove old tick labels before the scale moves |
| P8 | 2:40 and 6:00 | fundamentals Beat1, Beat2 | Captions break numbers: "rund 100 / W", "170 / 000 Mrd. kWh" | Q3 | should fix | Non-breaking spaces in numbers and units |
| P9 | 7:46-7:50 | fundamentals Beat3_Energieerhaltung | Warm plume only above the standing person, not above the equal seated one; top blob overlaps the ceiling slab | c13, c14 | should fix | Same plume for both, end it below the slab |
| P10 | 11:36-12:16 | fundamentals Beat5_Strahlung | "Q̇S = 576 W" panel and the Low-E and full-glass labels stay through lens, long-wave, greenhouse and winter steps | c15 | should fix | Fade them out before the lens opens |
| P11 | 11:36-11:52 | fundamentals Beat5_Strahlung | Lens rim touches the outer wall; its dashed leader crosses the room at head height and the wall | c14 | should fix | Move the lens outward, lead the line outside the room |
| P12 | 11:10-11:14 | fundamentals Beat5_Strahlung | Picture shows g⊥ = 0,60 (300 of 500 W/m²), caption says triple glazing lets "rund die Hälfte" through | Q3 | should fix | Match the drawn glass and number to the sentence |
| P13 | 12:20-12:30 | fundamentals Beat5_Strahlung | Norm line at the top right: "AbminderungsfaktorF_C" has no space | Q1 | should fix | Add the space |
| P14 | 12:42-12:55 | fundamentals Beat5_Strahlung | Thermometers "außen 22 °C / innen 30 °C" read as outdoor and indoor temperature, not as position of the blind | Q3 | should fix | "Raffstore außen: 22 °C im Raum" |
| P15 | 9:54-10:16 | fundamentals Beat4_Waermepumpe | Gas boiler floats in the middle of the room, no wall or bracket | Q5 | should fix | Hang it on the wall |
| P16 | 10:32-10:52 | fundamentals Beat4_Waermepumpe | "Abgas am Haus" has no arrow, "Abgas im Kraftwerk" beside it has one; the first label belongs to three bars but nothing links them | Q3 | should fix | Arrows from the three fuel bars to the label |
| P17 | 14:16-14:22 | fundamentals Beat6_ThermischeMasse | Window is tilted open at the top, cool air enters through the closed lower sash | Q4 | should fix | Lead the air through the tilt gap |
| P18 | 14:50-15:20 | fundamentals Beat7_SensibelLatent | Pot stays full with "m = 1kg" while 2257 kJ evaporate the whole kilogram; steam stops early; old panel "419 kJ" remains | Q4, c15 | should fix | Lower the water level in step with the energy, remove the old panel |
| P19 | 13:36-13:42 | fundamentals Beat6_ThermischeMasse | Caption "Tagsüber nimmt … Decke Wärme auf" while the picture starts at night with release arrows | Q3 | should fix | Start the picture by day |
| P20 | 0:02-0:44 | roadmap Beat1_Fahrplan | Cards small, about two thirds of the canvas empty | Q5 | minor | Enlarge the row of cards |
| P21 | 2:12-3:06 and 5:06-6:10 | fundamentals Beat1, Beat2 | Counting zeros is taught twice with very small text; 5:40-5:50 stands still | Q3, Q5 | minor | Shorten the second pass, enlarge the text |
| P22 | 1:34 | fundamentals Beat1_Leistung | Shower bar is cut at 2,2 kW for 2-3 s before the break mark appears | Q3 | minor | Draw the break mark with the bar |
| P23 | 9:06 | fundamentals Beat4_Waermepumpe | Frame around the COP bar cuts into the floor slab | c14, c18 | minor | Fit the frame to the bar |
| P24 | 8:08-9:52 | fundamentals Beat4_Waermepumpe | Expansion valve looks like a water tap | Q5 | minor | Use the valve symbol (two triangles) |
| P25 | 9:48 | fundamentals Beat4_Waermepumpe | Norm lines only about 10 px under the title box | c14 | minor | Move them down |
| P26 | from 17:10 | fundamentals Beat8_Zusammenfassung | Energy unit is kWh here, J in Beat3 | Q4 | minor | Show both once |
| P27 | 15:40-16:14 | fundamentals Beat7_SensibelLatent | Label "20,0 °C, x = 7,2 g/kg" sits at the end of the curve, not at its point; 7,2 − 3,8 is shown as 3,5 g | c17, Q4 | minor | Move the label; show 3,4 g |
| P28 | 16:36 | fundamentals Beat7_SensibelLatent | Window is one solid pale block | c3, Q5 | minor | Draw glass, frame and gap |
| P29 | 15:08 | fundamentals Beat7_SensibelLatent | Dimension line for 418 kJ overshoots the axis | c17 | minor | End it at the axis |

## Cooling (`❄️cooling`)

Good: system-sizing Beat2_VolumeFlowEquation and summer-strategy Beat2_SorptionsKuehlung have a clear order and correct numbers.

| # | Time | Clip and scene class | What is wrong | Concerns | Severity | Remedy |
|---|---|---|---|---|---|---|
| C1 | 1:15-1:17 | heating-comparison Beat1_WinterGains | Card "Auslegungsheizlast ohne Gewinne" fades in over "Person 120 W / Laptop 60 W" | c14, c15 | must fix | Remove the labels first |
| C2 | 1:38-1:52 | heating-comparison Beat2_SummerOverheat | Heat dots travel out through walls, roof and windows at θe = 32 °C and room 27-32 °C, against the gradient and against "Wärme staut sich" | Q4 physics | must fix | Reverse the dots, or drop them and let the heat stay inside |
| C3 | 1:38-3:30, 3:32-3:44 | heating-comparison Beat2, Beat3_CoolingSystem; internal-gains Beat1_OfficeRoom | Outdoor person with raised index finger; head and shoes pale blue unlike all other people | c7 | must fix | Replace by a neutral standing figure in the common colours |
| C4 | 4:26-4:44 | internal-gains Beat2_HumanFactor | Sleeping person floats above the ground line on a box in the air | c6 | must fix | Put a bed with legs on the line |
| C5 | 4:34-4:42 | internal-gains Beat2_HumanFactor | Ripples stay in empty air beside the walking and running person | c13 | must fix | Attach the ripples to the moving figure |
| C6 | 6:06 | internal-gains Beat3_DevicesLighting | "Besprechung" box lies over the still visible "ΣP_el = 460 W", "300/100/60 W" and "322 W" | c14, c15 | must fix | Fade the old values out first |
| C7 | 8:05-8:06 | internal-gains Beat5_Mitigation | "400 W / 420 W / 1200 W" sit on the right wall for about 1 s, then jump to the bar | c14 | must fix | Create them at the bar |
| C8 | 11:28 | solar-radiation Beat1_SolarIrradiance | I_s,max card fades in over the spectrum bar and its text, about 0.5 s | c14, c15 | must fix | Remove the bar first |
| C9 | 12:12 | solar-radiation Beat5_SolarCoolingLoad | "A = 1,2m·1,6m = 1,92m²" lies over the F_F fraction, about 0.75 s | c14 | must fix | Fade one out before the other appears |
| C10 | 12:18 | solar-radiation Beat5_SolarCoolingLoad | "F_C = 1,00→0,41" slides across the window and "1,92 m²"; scale 0-1 and "voll geschützt / ohne Schutz" lie over the window, about 0.8 s | c14 | must fix | Fade in at the final place, do not slide |
| C11 | 12:29.5-12:30 | solar-radiation Beat5_SolarCoolingLoad | "Leistung im Raum" over "wirksame Glasfläche", I_s,max card over the g⊥ bar, about 0.7 s | c14, c15 | must fix | Clear the old group first |
| C12 | 15:36-16:28 | summer-strategy Beat1_LastZuerstSenken | Same pointing person as above; from about 15:46 only this person has ripples, two seated people and the laptop have none | c7, c13 | must fix | Replace the figure, give all sources the same ripples |
| C13 | 17:28-18:08 (17:28, 17:35, 17:50, 17:57, 18:08) | summer-strategy Beat3_KomfortStrategie | Pulse fills the boxes with the text colour, so the text cannot be read, and enlarges them over their neighbours; question text touches the diamond; the runner dot crosses "24 h" and other text | c14 | must fix | Pulse only the border; lead the dot along the arrows |
| C14 | 1:12 | heating-comparison Beat1_WinterGains | η in "ηQS = 2700, ηQi = 1800" (from 3000 and 2000) is never explained | Q3 | should fix | Show "η = 0,9" once |
| C15 | 1:46-2:00 | heating-comparison Beat2_SummerOverheat | Leader of "gedämmte Hülle" runs through the letter g | c14 | should fix | Start the leader beside the text |
| C16 | 1:30-1:37 | heating-comparison Beat2_SummerOverheat | Empty house, only heat shimmer moves for about 8 s, while the caption says that gains become a problem | Q3 | should fix | Start sun and thermometer with the sentence |
| C17 | 3:16-3:30 | heating-comparison Beat3_CoolingSystem | Caption box 4-5 px under the ground band; label "Q̇T = 680 W" beside the wrong height of its segment | c14, c17 | should fix | Raise the scene, centre the label on its segment |
| C18 | 4:58-5:12 | internal-gains Beat2_HumanFactor | Panel-to-caption gap about 24 px; figures about 0.6 u tall, 10 s still; caption says Φ, formula says Q̇ | c14, Q3, Q5 | should fix | Enlarge the figures, use one symbol |
| C19 | 5:16-5:26 | internal-gains Beat2_HumanFactor | "120W" squeezed between ground line and panel | c14 | should fix | Put it beside the person |
| C20 | 5:26-5:34 | internal-gains Beat2_HumanFactor | Large person fades across the storey lines of the 50-person grid; the result 6000 W can be read for only about 2 s | c14, Q3 | should fix | Remove the person first, hold the result 4 s |
| C21 | 6:42-6:50 | internal-gains Beat3_DevicesLighting | Caption "Zusammen heizen Geräte und Licht", picture shows only lamps and P_Licht | Q3 | should fix | Show both sums and their total |
| C22 | 7:10-7:46 | internal-gains Beat4_CumulativeLoad | 36 s almost without change, only rings move; the formula appears three times | Q3 | should fix | Let each term light its source in the room |
| C23 | 7:46-8:00 and 8:44-8:52 | internal-gains Beat4, Beat5 | Boxes Sonnenschutz / Speichermasse / Nachtlüftung have different widths and gaps | c16 | should fix | One width, one gap |
| C24 | 8:04-8:50 | internal-gains Beat5_Mitigation | Bar for "10 Arbeitsplätze" beside a room with one person | Q3 | should fix | Label the room "1 von 10", or change the bar |
| C25 | 8:42-8:52 | transmission-humidity Beat1_TransmissionOpaque | Right heat arrow ends at the face of the seated person, left arrow runs into the floor slab | c14, c17 | should fix | Shorten the arrows to the inner wall surface |
| C26 | 9:14-9:32 | transmission-humidity Beat1_TransmissionOpaque | "d_D = 20,0 cm" only 19 px above the ground band | c14 | should fix | Raise by at least 8 px |
| C27 | 10:12-10:22 | transmission-humidity Beat3_LueftungslastImSommer | 8 s still, right two thirds almost empty | Q3, Q5 | should fix | Enlarge the room or bring the formula earlier |
| C28 | 10:22-11:14 and 15:52-15:58 | transmission-humidity Beat3; summer-strategy Beat1 | Warm air enters the upper window and leaves by the lower window although the slab between is closed | Q4 | should fix | Show a stair opening, or cross flow inside one storey |
| C29 | 11:00-11:09 | transmission-humidity Beat3_LueftungslastImSommer | Caption speaks of a plate heat exchanger, picture shows open windows | Q3 | should fix | Draw the exchanger |
| C30 | 11:10-11:15 | transmission-humidity Beat3_LueftungslastImSommer | Caption "… folgen in Kapitel 4", tag "← Lüftung · Kapitel 4" points back to an earlier video; old chart and formula remain | Q3, c15 | should fix | Say which video is meant, clear the old group |
| C31 | 12:00-12:06 | solar-radiation Beat5_SolarCoolingLoad | I_s,max = 800 is read as horizontal roof value, then called "je m² quer zur Sonne" and multiplied with a vertical window whose curve peaks at about 580 | Q4 | should fix | Use the value of the façade the window is in |
| C32 | 12:06-12:44 and 15:36-15:50 | solar-radiation Beat5; summer-strategy Beat1 | Sun rays pass through the solid parapet below the sill to the floor patch | c17 | should fix | Clip rays to the glass |
| C33 | 13:44-15:08 | system-sizing Beat3_IsolateAirflow | Balance very small and its fulcrum hangs without a stand; from 13:55 mostly two small formula panels in an empty canvas for over a minute | Q5, Q3 | should fix | Keep the room beside the formula, draw a stand |
| C34 | 15:36-16:28 | summer-strategy Beat1_LastZuerstSenken | Caption box 15 px under the ground band, link box 9 px above it | c14 | should fix | Raise the scene to 27 px or more |
| C35 | 15:50 | summer-strategy Beat1_LastZuerstSenken | Moon fades in on top of the fading sun | c15 | should fix | Sun out first |
| C36 | 16:02-16:28 | summer-strategy Beat1_LastZuerstSenken | Heat-recovery unit and duct ends float in the attic, connected neither to outside nor to the lower floor | c12 | should fix | Draw both ducts to the façade and into both storeys |
| C37 | 17:13-17:20 | summer-strategy Beat2_SorptionsKuehlung | "Keime mutieren; bevorzugt überleben die schädlichen" is scientifically doubtful (author's own wording, flagged only) | Q4 | should fix | Ask the author |
| C38 | 17:24-18:20 | summer-strategy Beat3_KomfortStrategie | Arrows between the lower boxes shrink to about 3 px, box gaps 8-15 px, no arrow from Zu-/Abluft to Aktive Kühlanlage; 17:37-17:45 still | Q5, c16, Q3 | should fix | Widen gaps to at least 40 px, add the missing arrow |
| C39 | 2:02-2:12 | heating-comparison Beat3_CoolingSystem | Q̇C arrow tiny on the ridge, 8 s still | Q5 | minor | Enlarge |
| C40 | 1:00 | heating-comparison Beat1_WinterGains | Tips of the loss arrows touch the bar | c14 | minor | Shorten |
| C41 | 3:46-3:58 | internal-gains Beat1_OfficeRoom | Wall-layer labels stay although the subject has changed | c15 | minor | Fade out |
| C42 | 4:44 | internal-gains Beat2_HumanFactor | Transition of the watt scale makes huge ellipses | Q1 | minor | Fade instead of morph |
| C43 | 6:08 | internal-gains Beat3_DevicesLighting | Top of the "Besprechung" box about 9 px lower than its neighbour; closed laptops look like dashes | c16, Q5 | minor | Align; draw open laptops |
| C44 | 10:22-11:14 | transmission-humidity Beat3_LueftungslastImSommer | "Zuluft" far from the inlet, air blobs cross the sofa | c17 | minor | Move label and path |
| C45 | 11:28-11:34 | solar-radiation Beat1_SolarIrradiance | "I_s,max  800" without "=" | Q1 | minor | Add "=" |
| C46 | 11:44-12:00 | solar-radiation Beat1_SolarIrradiance | South curve dips at 12 h | Q4 | minor | Smooth peak at noon |
| C47 | 9:42 | thermal-mass scene (physics Beat6_ThermischeMasse reused) | "1100Uhr": colon is swallowed | Q1 | minor | "11:00 Uhr" |
| C48 | 14:26-14:40 | system-sizing Beat3_IsolateAirflow | Ring around Q_S cuts the fraction line, ring around Δθ touches it | c18 | minor | Fit rings to the term |
| C49 | 15:02 | system-sizing Beat3_IsolateAirflow | 30·800 is shown as 23970; at 15:08 the text morph shows broken glyphs for 0.25 s | Q4, Q1 | minor | Round to 24000; fade |
| C50 | until 16:56 | summer-strategy Beat2_SorptionsKuehlung | Sorption chart without axis or scale, coil without label until 16:56 | Q3 | minor | Label at first appearance |

## Energy Balance (`📊️demand`)

Good: demand-power Beat1_LeistungUndEnergie (order power, sum, area) and Beat4_RichtigAuslegen, system-losses Beat3_Erzeugung (118, 107 and 26 + 74 kWh add up) and Beat4 (1,04·1,08·1,06·1,18 ≈ 1,40) are clear and correct. No air streams or air arrows anywhere (c11 kept). The tree icon beside "Holz" (29:12) is noted and left alone as the brief says.

| # | Time | Clip and scene class | What is wrong | Concerns | Severity | Remedy |
|---|---|---|---|---|---|---|
| E1 | 11:48-12:02 | regulations Beat2_Monatsbilanz | Ripples come from the lamp and the standing person, not from the seated reader upstairs; lamp ripples run through the floor slab | c13, c14 | must fix | Give the reader the same ripples, end them below the slab |
| E2 | 18:07-18:09 | demand-power Beat2_Normheizlast | "Interne Gewinne": lamp and standing person ripple, the seated reader does not. The standing person is squeezed between bookcase and wall and a loss arrow crosses the body | c13, c14 | must fix | Ripples for both; place the person in free floor |
| E3 | 19:17.5-19:18.5 | demand-power Beat3_Jahresdauerlinie | Enlarged red dot covers "in" of the axis label "Q̇ in kW" | c14 | must fix | Smaller pulse, or label 0.3 u higher |
| E4 | 31:38-31:47 | primary-energy Beat4_Referenzgebaeude | Two equal houses side by side: the radiator of "Ihr Entwurf" ripples, that of "Referenzgebäude" stays without for about 10 s and only starts near 31:48 | c13 "two equal devices behave the same" | must fix | Same ripples in both houses |
| E5 | 33:02-33:11 and 33:38-33:46 | certificate Beat1_BedarfVsVerbrauch | Person, sleeper and radiator ripple, the pendant lamp does not. Feet of the sleeper touch the right wall; ripples are dark red here, orange elsewhere | c13, c6 | must fix | Lamp ripples as in 11:46; move the sleeper 0.2 m; one ripple colour |
| E6 | 34:23.75-34:24.75 | certificate Beat2_DieSkala | Pulse fills the box "Endenergie" with cream, cream text on cream | c14 | must fix | Pulse only the border |
| E7 | 38:08-38:23 | practice Beat1_BerechnungVsAbrechnung | Edge of the green zone runs through the label "Bedarf = Verbrauch" for about 15 s | c14 | must fix | Move the label up along the diagonal or left of the zone |
| E8 | 40:54-41:01 | practice Beat3_SerienAbschluss | Card "4 · Kühlen": sun rays enter the upper window and pass through the solid floor slab to the ground floor | c17, Q4 | must fix | End the rays on the upper floor |
| E9 | 41:02-41:26 | practice Beat3_SerienAbschluss | Person and radiator ripple, the boiler in the same room does not (it does at 27:28). Boiler stands loose in the living room, the gas meter is as large as the seated person, the source battery taller than one storey | c13, c6 | must fix | Boiler ripples, on the wall; meter at true size |
| E10 | 41:33.75-41:34.5 and 41:45.5 | practice Beat3_SerienAbschluss | Old and new formula lie over each other ("Qh = 100 …" and "QE = Qh·eE = 100 … 1,40"), unreadable | c14, c15 | must fix | Fade out before fade in, as already done at 42:18 |
| E11 | 0:02-1:00 | roadmap Beat1_Fahrplan | 8 s still (0:06-0:14), card text tiny, two thirds empty; "Kältebedarf Q_c" here, "Kühlbedarf" at 9:36 | Q3, Q5 | should fix | Enlarge, one name |
| E12 | 1:14-1:28 | recap Beat1_Bilanzgrenze | Caption "Alles, was sie … kreuzt" but nothing crosses the line for 14 s; house only a quarter of the width | Q3, Q5 | should fix | Bring the first loss arrow into this sentence |
| E13 | 2:06-2:12 | recap Beat1_Bilanzgrenze | Q_h line with dots comes from outside through the parapet into the radiator and reads as heat from outside | c17, Q3 | should fix | Start it at a boiler inside |
| E14 | 2:26-2:34 | recap Beat2_Verlustseite | Dots for Q_V pass the closed window and look the same as those for Q_T | Q3 | should fix | Open the window, separate the colour |
| E15 | 3:49.75-3:50.5, 6:57.8, 7:29.8-7:30.6 | recap Beat2, Beat3 | Coloured patches fly across person, wall and bars on the way to the stack | c14 | should fix | Fade in at the bar |
| E16 | 4:24-4:34, 4:52-5:20 | recap Beat2_Verlustseite | 8 s and about 28 s almost still; panels stand unfinished: "Q_T = Σ(" 10 s, "Q_V =" 10 s, "Q_S =" 8 s (also Beat3) | Q3 | should fix | Show the panel when the formula is complete |
| E17 | 6:46 | recap Beat3_Gewinnseite | Caption calls F_F = 0,70 "Rahmenanteil". 0,70 is the glass share (cooling video: "Glasanteil"), the frame share is 0,30 | Q4 wording | should fix | "Glasanteil (Abminderung durch den Rahmen) F_F = 0,70" |
| E18 | 7:18 | recap Beat3_Gewinnseite | A_N = 60 m² for a two-storey house with 80 m² floor slab and 440 m³ (0,32·440 is about 141 m²) | Q4 numbers | should fix | Use about 140 m² and recompute Q_i, or explain 60 m² |
| E19 | 8:02-8:24 | recap Beat3_Gewinnseite | Second column keeps the label Q_g although it now holds Q_h + η·Q_g | c15, Q4 | should fix | Rename with the change |
| E20 | 8:28-8:46 | recap Beat4_WinterUndSommer | 3097 and 450 kWh stand there before the month is named; 18 s almost still | Q3 | should fix | Name January first |
| E21 | 9:04-9:12 | recap Beat4_WinterUndSommer | Card already says Juli and 6 K, bars are still January with the red Q_h gap | c15 | should fix | Change bars and card together |
| E22 | 6:02-7:00, 8:34-10:00, 11:46, 13:30 | recap Beat3, Beat4; regulations Beat2, Beat3 | Rays of one sun are not parallel (about 15° to the upper, 50° to the lower window); July rays cut the eave, the parapet and the radiator, January rays the bookcase | c17, Q4 | should fix | One sun angle for all windows, clip at the glass |
| E23 | 6:34-7:00 | recap Beat3_Gewinnseite | Overhang factor F_S: rays run straight through both canopies, no shade appears | c17, Q4 | should fix | Stop rays at the canopy, shade the glass below |
| E24 | 9:14, 11:44-12:10, 13:20 | recap Beat4; regulations Beat2, Beat3 | July gains are 713 kWh in the recap, but the July bar is 74 % of the January loss of 3097, about 2300 kWh; July irradiation 54 there, about 150 kWh/m² in the climate chart | Q4 numbers | should fix | One data set for all charts |
| E25 | 10:06-10:24 | regulations Beat1_GEGundNormen | Two still stretches of 7 s (10:04, 10:14) | Q3 | should fix | Build the cards with the sentence |
| E26 | 10:48-11:08 | regulations Beat1_GEGundNormen | Third card has another tab height, its icon and text sit 10-30 px higher; arrows suggest derivation while the caption says "Daneben stehen" | c16, Q3 | should fix | One card template; remove the arrows |
| E27 | 12:42-12:58 | regulations Beat2_Monatsbilanz | Annual column Q_h,a, the sum of twelve months, is only as high as the red rest of January alone; no note on the scale | c17, Q4 | should fix | Own scale with a number |
| E28 | 12:29-12:31, 12:41-12:43 | regulations Beat2_Monatsbilanz | Beige and red bars fly crosswise over the other chart bars | c14 | should fix | Move them one after the other, or fade |
| E29 | 13:26-13:38 | regulations Beat3_Klimadaten | "je Orientierung", but only one unlabelled series of bars | Q3 | should fix | Show at least south and north with labels |
| E30 | 14:58-15:08, 15:30-15:38 | regulations Beat4_Gradtagszahl | 10 s and 8 s still | Q3 | should fix | Let the marker run over the heating days |
| E31 | 16:58-17:04 | demand-power Beat2_Normheizlast | "Die Spitze dieser Kurve … Norm-Heizlast": the drawn peak is about 5,6 kW, the Norm-Heizlast is 6,08; the sorted curve of the same data starts at 6,08 (19:12) | Q4 numbers | should fix | Let the peak of the year curve reach 6,08, or show the difference |
| E32 | 17:25-17:33 | demand-power Beat2_Normheizlast | 8 s still, house without ground, right side small text | Q3, Q5 | should fix | Keep the loss dots running, larger text |
| E33 | 17:49-17:51 | demand-power Beat2_Normheizlast | Red room frame morphs across the head of the reader, the bookcase and the slab | c14, c18 | should fix | Fade the frame in per room |
| E34 | 18:18-18:24 | demand-power Beat2_Normheizlast | Caption about air exchange, nothing changes at the window | Q3 | should fix | Tilt the window |
| E35 | 19:40-19:48, 20:14-20:26 | demand-power Beat3, Beat4 | Still for 8 s; the same curve is drawn for the 4th time (15:42, 17:00, 18:50, 20:14) and then only a dot runs along it | Q3 | should fix | Keep the sorted curve and build on it |
| E36 | 22:32, 24:26 | reused heating clip 🧮️calculation; system-losses Beat3_Erzeugung | Efficiency 0,95 (expenditure 1,05) stands against gas boiler e_g = 1,18 and condensing boiler 1,07, no explanation | Q4 numbers | should fix | One value, or one sentence on the difference |
| E37 | 20:04-20:12 | demand-power Beat3_Jahresdauerlinie | Caption "Volllast läuft ein Gebäude nur einen Bruchteil des Jahres": a word is missing, and 1924 h is an equivalent, not a running time at full load | Q4 wording | should fix | "Umgerechnet auf Volllast läuft die Anlage nur 1924 Stunden im Jahr." |
| E38 | 21:32-21:44 | demand-power Beat4; reused heating clip 🧮️calculation | Q_h is 11700 kWh/a, two seconds later 11500 kWh/a | Q4 numbers | should fix | One value in both clips |
| E39 | 22:44-22:50 | reused heating clip 🧮️calculation | Caption "rund 14000 kWh/a", panel 14100 (sum 14063) | Q4 numbers | should fix | Use 14100 in both |
| E40 | 22:54-23:46, 25:30-25:38 | system-losses Beat2_UebergabeVerteilungSpeicherung, Beat4_Anlagenaufwandszahl | "unbeheizter Keller" stands above the ground line, its label under the soil; in the scene before, the cellar is in the ground | c2, Q5 | should fix | Ground line at the ground-floor slab |
| E41 | 23:06-23:30 | system-losses Beat2_UebergabeVerteilungSpeicherung | Flow band ends in mid-air of the empty cellar, storage and boiler appear only at 23:32; the band is as thick as the sofa is high and reads as an air duct | c12, c17 | should fix | Draw the pipe to storage and boiler from the start |
| E42 | 23:06-23:44 | system-losses Beat2_UebergabeVerteilungSpeicherung | Legend says "Blau: Nutzenergie", the band is teal, the same colour as the windows | Q3 | should fix | Name the colour shown, or use a small swatch |
| E43 | 23:06-26:40 | system-losses Beat2, Beat3, Beat4 | "=" touches the fraction bar ("=104kWh"); symbol and value sit about 15 px above the word at the left | c14, c16 | should fix | Gap of 10 px, one baseline |
| E44 | 21:20, 24:02-25:28 | demand-power Beat4; system-losses Beat3_Erzeugung | Heat pump is a narrow cabinet with a waving handle, no fan; the same icon is called "Erzeuger" at 21:20 | Q5 | should fix | Outdoor unit with fan |
| E45 | 25:20-25:28 | system-losses Beat3_Erzeugung | Frame around "Wärmepumpe e_g" overlaps the soil band; the fraction is only about 6 px below it | c14, c18 | should fix | Move the row down 20 px |
| E46 | 25:30-25:38 | system-losses Beat4_Anlagenaufwandszahl | Flue leaves through the wall and rises between two white lines without base or roof; the gas band cuts the wall | c12, Q5 | should fix | One flue pipe over the roof |
| E47 | 25:59-26:07 | system-losses Beat4_Anlagenaufwandszahl | 8 s still, right third empty | Q3 | should fix | Keep the small section on the right |
| E48 | 27:12-27:36 | primary-energy Beat1_DreiBilanzgrenzen | Heat dots start in the soil from nothing, the boiler comes later; it is about 35 px tall and floats in the annex; the gas meter is half buried and cut by the dashed boundary; the two people have no ripples | c17, c13, Q5 | should fix | Boiler first, larger and on the wall; meter on the wall |
| E49 | 27:36-27:42 | primary-energy Beat1_DreiBilanzgrenzen | Boundary "Quelle" encloses an empty left half for 6 s | Q3 | should fix | Show the source with the boundary |
| E50 | 27:42-28:00 | primary-energy Beat1_DreiBilanzgrenzen | "Vorkette: eigener Maßstab" only 9 px under its box; the transport pipe runs behind the plant and through the frame | c14, c12 | should fix | More space; pipe ends at the plant |
| E51 | 28:00-28:14, 28:52 | primary-energy Beat1, Beat2 | Caption says "Gebäudeenergiegesetz", picture says "GModG, vormals GEG" | Q3 | should fix | One name, change explained once |
| E52 | 28:14-28:30 | primary-energy Beat2_Primaerenergiefaktor | 16 s only one formula in an empty canvas | Q3, Q5 | should fix | Bring the bars with the first sentence |
| E53 | 28:40-29:40 | primary-energy Beat2_Primaerenergiefaktor | Table fills only the upper half, source icons about 65 px | Q5 | should fix | Enlarge to the free height |
| E54 | 29:22-29:30, 30:10-30:32 | primary-energy Beat2, Beat3 | Caption "Umweltwärme aus Luft oder Erdreich", picture a sun; row is called "Umgebungswärme" | Q3 | should fix | Air or soil icon, one word |
| E55 | 29:54-30:32 | primary-energy Beat3_Rechenbeispiel | Boiler (30 px) stands outdoors on a pipe; its ripples float about 50 px above it; meters lie in the soil | c13, Q5 | should fix | Boiler in the house, ripples at the device |
| E56 | 30:50-31:18 | primary-energy Beat3_Rechenbeispiel | 28 s almost still | Q3 | should fix | Compare 140 to 31 and 154 to 56 in steps |
| E57 | 31:28-31:38 | primary-energy Beat4_Referenzgebaeude | Bars 154 and 56 with "?" are gone after about 3 s, then two thirds of the canvas empty | Q3 | should fix | Keep the bars |
| E58 | 32:42-32:54 | certificate Beat1_BedarfVsVerbrauch | "Blatt Papier" is twice as tall as the people and stands on the ground like a building, no content, 7 s still | c6, Q5 | should fix | A sheet in the hand, or an enlarged sheet beside the people |
| E59 | 32:58-33:46, 36:48-37:48, 38:48-40:20 | certificate Beat1; practice Beat1, Beat2 | Building floats without ground band, other scenes have one | c2 | should fix | Add the band |
| E60 | 33:14-33:32, 36:50-37:00 | certificate Beat1; practice Beat1 | Bars without axis, unit or value | Q4, Q3 | should fix | Add unit and values |
| E61 | 34:06-34:28 | certificate Beat2_DieSkala | Arrow "Endenergie am Zähler" points at about 195, then "Endenergie" at about 72, while the design has 140 (class E) | c17 | should fix | Point at 140 |
| E62 | 34:34-35:20 | certificate Beat2_DieSkala | Class limits 30-250 vanish just when 140 and 31 have to be read | Q3 | should fix | Keep the numbers |
| E63 | 35:08-35:18 | certificate Beat2_DieSkala | Umweltwärme is now 69 "netto", before it was 88 (26:28) and 74 (30:12) | Q4 | should fix | Name the base each time, or use one value |
| E64 | 35:26-35:36, 35:46-35:56 | certificate Beat2, Beat3 | 8 s still; then an empty box and an empty document | Q3 | should fix | Fill the lines with the sentence |
| E65 | 36:08-36:20 | certificate Beat3_PflichtangabenUndFolgen | Value and following label only about 10 px apart, other gaps 40 px, so pairs cannot be recognised; class tile not in the value column | c16 | should fix | Equal pairs, larger gap between pairs |
| E66 | 36:38-36:46 | certificate Beat3_PflichtangabenUndFolgen | Green modernisation outline stays while the label says that no measure is possible | c15 | should fix | Remove the outline |
| E67 | 37:14-37:44 | practice Beat1_BerechnungVsAbrechnung | Lowest sun ray passes through sill and parapet | c17 | should fix | Clip at the glass |
| E68 | 38:38-38:46 | practice Beat1_BerechnungVsAbrechnung | All points move onto "Bedarf = Verbrauch" while the axis still says "Verbrauch, gemessen": the picture claims that measured equals calculated | Q4 | should fix | Drop the measured axis, compare two calculated buildings |
| E69 | 38:48-40:20 | practice Beat2_HydraulischerAbgleich | Four rooms with radiators and no window; the same two people are copied twice, without ripples beside rippling radiators | c8, c13 | should fix | Window above each radiator, four different people |
| E70 | 39:20-39:34 | practice Beat2_HydraulischerAbgleich | Flow is 2,0 to 0,4, but pipes and radiators look the same in all rooms | Q4 | should fix | Dot density and ripples in proportion to the flow |
| E71 | 39:42 ff | practice Beat2_HydraulischerAbgleich | Radiator valves hang under the floor slab | c12, Q5 | should fix | Draw them at the radiator |
| E72 | 40:10-40:20 | practice Beat2_HydraulischerAbgleich | Caption and picture say "GEG Abs. 60c", the header "GModG § 60c" | Q4 wording | should fix | "§ 60c" and one name of the law |
| E73 | 41:36-42:30 | practice Beat3_SerienAbschluss | Loss segments in four colours without a legend; "Gaskessel" and "Wärmepumpe" sit directly on their class tiles (about 2 px); 41:48-41:58 and 42:08-42:18 still | c14, Q3, Q5 | should fix | Legend or one loss colour, 10 px gap |
| E74 | 5:12, 14:32, 14:48 | recap Beat2; regulations Beat3, Beat4 | Degree sign sits on the C ("20°C") in captions; ρ label outside its box | Q1 | minor | Thin space |
| E75 | recurring | all clips | Decimal comma touches the next digit ("1,3kW", "11" for 1,1), no space before units; full stop is swallowed after inline formulas ("Q_h.", "kWh.") | Q1 | minor | Fix once in the formula and caption helper |
| E76 | 9:16-9:55 | recap Beat4_WinterUndSommer | Dimension arrow squashed to an "I" in the thin red gap | Q5 | minor | Arrow outside with leader |
| E77 | 3:22 ff, 21:56, 22:10, 30:36 | recap Beat2; heating clip; primary-energy Beat3 | Count-ups show false equations ("5%·11500 = 0", "30 m·10 W/m·3000 h = 60", "f_P = 0,0" with Q_P = 140) | Q4 | minor | Fade in the result |
| E78 | 15:12 | regulations Beat4_Gradtagszahl | Daily curve lies below the monthly curve on average | Q4 | minor | Same mean |
| E79 | 16:00 ff | demand-power Beat1_LeistungUndEnergie | Month names with descenders sit higher than the others | c16 | minor | Align on the baseline |
| E80 | 16:36, 20:24, 21:20 | demand-power Beat1, Beat4 | Second caption line holds a single word ("kWh.", "Kurve.", "ab.") | Q5 | minor | Balance the line break |
| E81 | 25:06-25:18 | system-losses Beat3_Erzeugung | JAZ panel is 40 % empty for 12 s | Q5 | minor | Let the frame grow with the content |
| E82 | 29:30 | primary-energy Beat2_Primaerenergiefaktor | f_P becomes f_P,nren without a word | Q3 | minor | One symbol |
| E83 | 30:34-31:22 | primary-energy Beat3_Rechenbeispiel | Meters stay in the soil after the houses are gone; "Endenergie" and "Primärenergie" only about 20 px apart | c15, c14 | minor | Remove the meters, widen |
| E84 | 32:02 | primary-energy Beat4_Referenzgebaeude | "0,55·120" stands on the bar of 120, not at the red bar of 66 | c17 | minor | Move it to the red bar |
| E85 | 2:22-5:53 | recap Beat2_Verlustseite | Ventilation has the same colour as the outer wall in the stack | Q3 | minor | Own colour |
| E86 | 21:44 | reused heating clip 🧮️calculation | Sofa blue here, grey in all other scenes | Q5 | minor | One colour |
| E87 | 37:41 | practice Beat1_BerechnungVsAbrechnung | Cloud is cut by the left frame edge while it moves in | Q1 | minor | Fade in place |
| E88 | 39:34-40:20 | practice Beat2_HydraulischerAbgleich | Bulbs of the thermometers are empty while the column is filled | Q5 | minor | Fill the bulb |
| E89 | 40:22-40:30 | practice Beat3_SerienAbschluss | Five empty cards for 8 s, card titles not on one baseline | Q3, c16 | minor | Pictures with the cards, one baseline |
