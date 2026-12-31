# Full pass: heating B (convection, solar-gains, internal-gains, calculation)

Clips under `🎓️teaching/🏛️architecture/⚡️energy/🔥️heating/🎬️clip/`. Review renders: preview profile, German, 1280 x 720, 6 fps, `LAYOUT_CHECK=1`; contact sheets with one frame per 1.5 s. Stills: `~/Desktop/semio-screenshots/full-pass/heating/`. All 18 scenes were rendered and looked at before the first change; the state of every scene is in the last table.

## Defects found and changes

### convection

| Clause | What was wrong | What changed |
| --- | --- | --- |
| intro | Caption says two paths, the picture showed only air. Sparse dots, no word which air is warm. House without ground. θ_i touched the roof. | Path 1 with heat arrows through roof and walls ("durch die Hülle"), then the windows swing open and path 2 starts ("mit der Luft"), warm and cold named at both windows; ground and snow. |
| formula | The panel appeared at once while the picture stood still. | The formula builds term by term; each term lights its place: house air for V, the exchange for n, a 1 m³ cube at true size for c, both temperatures for Δθ, with a word beside each symbol. |
| recap | Three cards at once, fraction on the card border, panel against the caption (0.03 u). | One card after the other with the ring on its term, value counted; panel 0.2 u from ground and caption. |
| bars | Envelope arrows flashed for one second. | Envelope arrows stay while Q_T is the subject, both streams run when both are added. |
| wrg | Windows stayed open while the caption speaks of heat recovery; "-0 W" flashed over the total. | Windows close, a counterflow exchanger shows warm exhaust giving heat to the cold intake, 0 °C becomes 16 °C while η rises to 0.8. |
| link | Two chips of different width. | Two equal cards; upper window open, lower one tilted. |

### solar-gains

| Scene | What was wrong | What changed |
| --- | --- | --- |
| all | The fade of every sun ray ran in screen direction, so rays from a sun on the left faded out at the house instead of at the sun. Rays shifted by up to 0.6 u behind the window. | `_soft_ray` fades along the ray; rays run straight through the wall; rays that hit the sill end on the sill. F_S has its own colour (it looked like A and F_C). |
| 1 Verlust zu Gewinn | "Gleichzeitig" with the loss switched off and only a sun; "Boden" on the soil band; gain bar sunk into the ground, unit at the frame edge. | Loss goes on at the right while the sun enters through the windows; roof and wall rays come when they are named; people glow when Q_i is added; bar on its own axis with a counted total. |
| 2 Bestrahlung | "Auf jeden Quadratmeter" was not shown; 1,2 m across the wall edge; F_F in the glare lines; panel over the wall; sheet rays in random places. | A lit 1 m x 1 m tile with 400 W; dimensions inside the wall; three values in one column in the order of the formula; A keeps standing beside the window when F_F takes its place. |
| 3 g-Wert | Three shares at once; the 10 % inward were hardly visible; label on the beam. | Reflected, absorbed, transmitted one after the other with their bar segment; heat streams from the panes with 20 % and 10 %; g = 0,50 + 0,10 = 0,60 beside its brace. |
| 4 Saisonale Winkel | Dimension crossed by rays; both captions lay over each other for 3 s; sunlit patch inside the wall in summer; bookshelf in front of the wall the caption speaks of. | Season marks at the ends of the sun path; the dimension leaves before the rays come; one tag goes before the next comes; rays end on the sill; back wall free. |
| 5 Verschattung | The unshaded summer rays were never removed and crossed the lowered blind (the leftover reported before); F_C fell to 0 and rose again to 0,15; "Dachüberstand" crossed by rays; "außen" on the soil; blind flew in through the title. | Leftover rays removed; blind unrolls from its head box; F_C goes once from 1 to 0,15; two gauges F_C and F_S light up when their term appears in the formula; the summer sun stands on the line of its rays; labels free. |
| 8 Hauptgleichung | Text on an empty canvas for 35 of 60 s. | New picture: the window in section stays for the whole scene. Every symbol appears at its part, then in place in a list with word and unit and in the formula; nothing travels over other text. The columns appear with their factor. "ring": the blind really comes down and the power falls to 35 W, then back to 232 W. "store": room temperature of a sunny day from 6 h on, too warm above 25 °C. "mass": 9 600 kg · 1 000 J/(kg K) · 2 K = 19,2 MJ. "release": heavy against light room, moon, slab gives heat back. |

### internal-gains

| Scene | What was wrong | What changed |
| --- | --- | --- |
| 1 Winterhaus | Snow falling from a starry sky; label on a head; caption 0.03 u under the ground; the statement about the two standards had only one text label. | Stars only; labels free; two bars: heating demand after DIN V 4108-6 minus Q_i, heating load after DIN EN 12831-1 without gains (shares from the running example). |
| 2 Personen | The card faded in over the moving bar; 80 W written three times. | "fühlbare Wärme" first, then 80 W, then one 120 W bar with the thirds and 80/120 = 2/3. |
| 3 Geräte | "Σ = 0 W" and "0 W" before the room was there; values on each other. | Values appear with their segment; "150 W Strom → 150 W Wärme" counts with the cables. |
| 4 Beleuchtung | Light cone through server and shelf; Q far from the lamp; ripples not in step; person, laptop and server silent. | Lamp between server and shelf, leader to the lamp, all sources ripple in one step, the lit patch turns warm before the plumes rise. |
| 5 Summe | Density formula lay on the floor slab; heading glyphs mixed during the morph; watts per square metre only as a number. | The section leaves before the plan comes; plan first, then the formula; heading changes without mixing; 1 m grid with one lit tile of 14,5 W; Q̇_i over the season becomes Q_i. |

### calculation

| Scene | What was wrong | What changed |
| --- | --- | --- |
| Verluste | Formula before the flows; "Boden 240 W" against the caption; "660 W" under an arrow; the ventilation window never opened. | Parts one after the other, then the formula; casement swings open; streams end before the sofa. |
| Scene2 | Closed window in the ventilation house; snow line through both rooms; H fractions on their labels; the coloured area included days above 15 °C although the number does not; the old row stayed over the new equation; the area melted into the symbol. | Open casement; ground cut out under the houses; the gap holds the thermometer with Δθ = 20 K both houses share, then H = Q/Δθ. Only counted days are strong. The house, the shrunken chart and a clock stand over their terms. Old row removed. No tree. |
| Gewinne | Cat behind the sofa, radiators without ripples among the sources, brace through the subtitle. | Cat in the sun patch in front of a shelf, no radiators, symbol after the picture. |
| Scene4 | Two rows on each other, "leicht" and "mittel" with the same η, η before it was explained, text-only end. | Free rows; medium against heavy; the outline of all gains, then the green part, then η; room turns red in the surplus; two bars (Q_S + Q_i, η·Q_g and unused) beside the equation. |
| Hauptgleichung | Sun rays fanned out, front-view radiator in the middle of the room, picture gone when the equation came. | Parallel rays, side-view radiator under the window, bars stay and split into Q_T, Q_V, Q_S, Q_i when the equation is written out. |
| Anlagenverluste | Q_h and Q_h,ce in one red; "30 m Rohr" in the ripples; the last caption showed only the insulation. | Own colour for the emission loss, labels free, in the last clause the heated envelope grows around the cellar. |

## Second look at solar 1, 3, 4 and Anlagenverluste

| Scene | What was still wrong | What changed |
| --- | --- | --- |
| solar 1 | The last dot of the roof stream touched "Dach 360 W"; "Boden 240 W" stood close to its dots; the wall stream began inside the wall. | Both labels further out; the wall stream begins in the room and crosses the wall. |
| solar 3 | g stood double for a moment when it lit up before going into the formula. | The symbol lights up in place without growing. The same helper serves solar 2 and 5. |
| solar 4 | Nothing. | Nothing. |
| Anlagenverluste | The five symbols of the sum lay as larger copies on their rows; the row of Q_h left before its symbol had gone into the sum; the caption names generator, store, pipes and radiator while nothing in the picture showed it; the ripple of the store ran into "unbeheizter Keller". | Copies in the size of the row; Q_h leaves after its symbol is in the sum; the four parts give off heat one after the other in the order of the caption; the ripple is smaller and higher, the label lower. |

The two heat streams in solar 3 rest for about 2.5 s while the formula builds; left so, the formula is the subject there.

## Plant equipment test

`scenes.test_heating_plant_equipment_has_one_metre_and_connected_flue`: boiler, tank, radiators and thermostat take one metre (room height / 2,5 m), the flue starts on the boiler and ends at 2,55, the pipes end at boiler, tank and radiators. The house had been moved 0,25 to the right after the test was written; expected x positions updated, nothing else.

## Decisions

- The Dachüberstand in scene 5 is drawn at the window head as before: only there a depth that also exists in practice gives F_S = 0,8 at 20°. Scene 4 shows the real roof edge.
- Room temperature curves: 52 m³ behind three example windows, 15 and 50 Wh/(m³K), 40 W/K; checked against an ODE solver.
- Changed tests follow corrected behaviour: card in internal-gains 2 (removed), `open_window` in Verluste (never opened), bar growth, camera positions of the houses, leftovers of the solar main equation.

## State of every scene

"Seen" means all sheets (one frame per 1.5 s) of the code as it is now. The checker reports every caption with "caption has N lines"; that notice also appears on two-line captions and is left out here.

| Scene | Seen in the final state | Checker, last render |
| --- | --- | --- |
| convection Beat1 | yes; after that only the source chips were narrowed to the card width, that passage looked at again | 2: θ_e against the bounding box of the roof, no contact in the picture |
| solar 1 | yes, two frames per second; the loss clause again after the corrections | clean |
| solar 2 | yes; the handover into the formula again after the shared helper changed | 6: copies of I_s, A, F_F over themselves while the term lights up |
| solar 3 | yes, two frames per second; the handover of g again at four | 4: g⊥ over an identical copy of itself |
| solar 4 | yes, two frames per second, nothing to correct | clean |
| solar 5 | yes; the handover into the formula again after the shared helper changed | F_S, F_C copies over their own readout |
| solar 8 | yes | clean |
| internal 1, 2, 3, 4 | yes | clean |
| internal 5 | yes | faint 1 m grid lines behind "A_N = 20 m²", intended |
| Verluste | yes | 2: "Dach 356 W" against the bounding box of the roof, no contact |
| Scene2 | yes, the passage with the two houses also at 4 frames per second | 4: invisible points |
| Gewinne | yes | clean |
| Scene4 | yes | "g" and "Q" of two rows, 0.00 units |
| Hauptgleichung | yes | 3: "16000 kWh/a" over an identical copy |
| Anlagenverluste | yes, two frames per second; every corrected passage again in the last render, the cellar also enlarged | clean |

## Tests

- Own clips and shared heating architecture, run again after the last change: 13 + 22 + 14 + 10 + 28 + 13 = 100 run, 100 pass.
- Visuals `🐍️scenes.py`: 15 run, plant equipment test passes; 1 error in a ventilation clip (`at_m` not defined).
- Visuals `🐍️staffage_only.py`: 41 run, 14 failures left at the second look, 27 before the pass. The diagrams of these four clips are now declared with a reason (heat exchanger section, factor columns, window section of solar 8, frame detail, day curves, ground section), one stale entry was removed, the heating architecture test has its projection. One heating failure stays and was there before: internal-gains 5 shows a floor plan, and the test knows one projection per clip only. The other failures belong to ventilation, cooling, demand, physics.
- Visuals `🐍️course_staffage.py`: 1 failure, 3 casts without a user. `shared-radiator-thermostat-front` lost its users in calculation (side view now) and demand; the manifest was left as it is.
- Visuals `🐍️integration.py`: 15 failures, all in cooling, ventilation and physics scenes. `🐍️media_staffage.py`: 6 errors, `jsonschema` is not installed here.
- Visuals main file, cooling kit, icons, labels, section consumers, sections, transforms, window in wall: pass.

## Open

- Δθ, η and Σ sit a little above the line in every formula; this comes from the shared math font.
- The shared `sun_beams` fades its rays from the wrong end, as `_soft_ray` did; corrected locally in calculation only.
- Some captions leave a single word in the second line ("2300 W.", "Person."); caption texts were not to be changed.
- In the loss scenes, people and lamp have no heat ripples; they are drawn only where the gains are the subject.
- Reviewed in German and in the preview profile only. Posters were not made again.
