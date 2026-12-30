# EN 1997 in the browser: what to check (24 December)

No page was opened and no site was built for this list. The numbers come from the Rust test `the_edits_of_the_web_page_give_these_numbers` (`🎬️scene/🧪️tests/🌍️web-edits`), which makes exactly these edits in the document the example opens. The independent Python oracle gives the same utilisations for all three edits. Values in the table are rounded; the 3D labels are quoted as they appear.

## 1. Open the example

The page opens the example `demo`: "Compliant project with excavation and earthquake" / "Konformes Projekt mit Baugrube und Erdbeben". "Compliant project" / "Konformes Projekt" is almost the same document: its excavation is 4 m instead of 6 m deep and its retaining wall has no earthquake. To tell them apart, look at the embedded wall: 6.00 m retained height is `demo`.

| Row | Utilisation | 3D label |
|---|---|---|
| "Bearing resistance" / "Tragfähigkeit" of footing-F1 | 0.17 | "FoS 2.61 (utilisation 0.38)" / "Sicherheit 2,61 (Ausnutzung 0,38)": sliding governs |
| "Serviceability settlement" / "Setzung (GZ 2)" | 0.18 | "s = 4.4 mm (limit 25.0 mm)" / "s = 4,4 mm (Grenzwert 25,0 mm)" |
| "Overall stability …, worst slip circle of the search" / "Gesamtstandsicherheit …, ungünstigster Gleitkreis der Suche" | 0.93 | "F_s (Bishop, characteristic) = 1.35, design F_d = 1.08" / "F_s (Bishop, charakteristisch) = 1,35, Bemessungswert F_d = 1,08" |
| "Required embedment vs provided" / "Erforderliche Einbindung gegen vorhandene" (row group "Embedded wall in soil and water …") | 0.80 | "FoS 1.25 (utilisation 0.80)" / "Sicherheit 1,25 (Ausnutzung 0,80)" |

- No row fails. Many rows are open, "Unverified basis" / "Ungeprüfte Grundlage", because norm values are not confirmed yet. This is intended.
- Modes: "Ground model" / "Baugrundmodell", "Foundations" / "Gründungen", "Retaining" / "Stützbauwerke". The slope has no window of its own; select it in the 3D view or in the outliner.
- There is no time slider. It appears only when an oedometer test is entered (section 6).

## 2. Make the footing narrower

Mode "Foundations" / "Gründungen", window "Footing and contact pressure" / "Fundament und Sohldruck", field "Width B" / "Breite B": 2.5 → **1.0**.

| | Before | After |
|---|---|---|
| "Bearing resistance" / "Tragfähigkeit" | 0.17, open | 1.04, **Fail / Nicht erfüllt** |
| "Serviceability settlement" / "Setzung (GZ 2)" | 4.4 mm, 0.18 | 7.4 mm, 0.30, still open |
| "Sliding resistance" / "Gleitwiderstand" | 0.38 | 0.38, unchanged |

- 3D view, must change: the footing becomes narrower and turns to the failing state, the pressure bulbs and the failure wedges shrink, the settlement dish becomes deeper. Labels: "FoS 0.96 (utilisation 1.04)" / "Sicherheit 0,96 (Ausnutzung 1,04)" and "s = 7.4 mm …" / "s = 7,4 mm …".
- Must not change: wall, slope, pile, excavation. The soil block may be redrawn because the site is measured anew.
- With 1.5 instead, nothing fails: bearing 0.41, settlement 6.0 mm.

## 3. Make the slope steeper

Select "Slope slope-S1" / "Böschung slope-S1", properties window, field "Slope angle" / "Böschungswinkel": 25 → **35**.

| | Before | After |
|---|---|---|
| "Overall stability …" / "Gesamtstandsicherheit …" | F_d 1.08, utilisation 0.93 (state of 10:56: 0.92), open | F_d 0.72, utilisation 1.38 (state of 10:56: 0.73 and 1.37), **Fail / Nicht erfüllt** |
| "Bearing resistance" / "Tragfähigkeit" of the footing | 0.17 | 0.17, unchanged |

- 3D view, must change: the slope, the slip circle and all twelve slices. Labels: "FoS 0.72 (utilisation 1.38)" / "Sicherheit 0,72 (Ausnutzung 1,38)" and "F_s (Bishop, characteristic) = 0.91, design F_d = 0.72" / "F_s (Bishop, charakteristisch) = 0,91, Bemessungswert F_d = 0,72".
- The sliding body is a thin skin along the surface. That is right for sand without cohesion and not a drawing fault.
- Must not change: footing, walls, pile.

## 4. Shorten the excavation wall

Select "Embedded wall ewall-E1" / "Eingebettete Wand ewall-E1", properties window, field "Provided embedment" / "Vorhandene Einbindetiefe": 6 → **4**.

| | Before | After |
|---|---|---|
| "Required embedment vs provided" / "Erforderliche Einbindung gegen vorhandene" ("Embedded wall in soil and water …") | 5.13 m of 6.00 m, 0.85 (state of 10:56: 4.80 m, 0.80), open | 5.13 m of 4.00 m, 1.28, **Fail / Nicht erfüllt** |
| "Terzaghi prism …" / "Terzaghi-Prisma …" | 0.22 (state of 24 December, 10:56: 0.20) | 0.33, still open |

- 3D view, must change: the wall becomes shorter, and streamlines, pore pressure and heave prism move with its foot. Labels: "ewall-E1 t = 4.00 m" / "ewall-E1 t = 4,00 m" and "FoS 0.78 (utilisation 1.28)" / "Sicherheit 0,78 (Ausnutzung 1,28)".
- **Critical gradient:** drawing and row both show 1.00, before and after the edit. The delivered state of 10:56 shows 1.10 in both for the opened example and 1.10 against 1.00 after this edit; the live sources take the lightest layer between excavation and foot for both. Not compiled yet.
- The row group "Embedded retaining walls" / "Verankerte und eingespannte Wände" shows 2.55 m required embedment. It is the same wall in dry ground; the row with water governs.
- Must not change: slope, footing, retaining wall.

Undo brings back every number and the same picture; the test compares all parts of the scene.

## 5. English and German

- Switching the language changes texts only. German uses a decimal comma.
- Names such as footing-F1 or slope-S1 are the entered names of the example and stay the same in both languages.
- With DA2 chosen, German reports call the approach "DA2*". Both have the same factors here.

## 6. What was wrong and is corrected

| Shown before | Now |
|---|---|
| Two settlements: 4.4 mm in the row, 3.3 mm in the 3D label and the diagram | 4.4 mm everywhere |
| "Critical slip circle" was not the circle of the check: F 1.47 against 1.35 | the governing circle of the check is drawn, and the comparison row "simplified Bishop" uses it too |
| "FoS" also from investigation depth, soil correlation or earth pressure regime (retaining wall "FoS 1.00") | only from checks against a resistance; other entities show "Utilisation" / "Ausnutzung" |
| Retaining wall drawn 5.2 m high with 87.8 kN/m, calculated with 4.0 m and 54.7 kN/m | drawn as calculated; the field says "Wall height from base to top" / "Wandhöhe von der Sohle bis zur Krone" |
| Critical gradient 1.12 in diagrams, 1.10 in the row | 1.00 in both, see section 4 |
| Consolidation times for sand, from an assumed clay permeability | a time only with an oedometer test |
| Angular distortion between footings that have no entered position | only from the rows of the report |
| Anchor without a test: "R_a = 1000000000 kN" | the name only |
| Bars without a value, three diagrams with nothing in them, pore pressure upside down | gone, and drawn downwards |
| "Eingespannte Wand" for a wall that is free at its foot, "Vertikale ständig Last", "Geist des unverformten Bodens" | "Eingebettete Wand", "Ständige Vertikallast", "Geländeoberfläche vor der Setzung" |

## 7. Vertices, memory and time

| Document or input | Vertices |
|---|---|
| Example `demo` | 29,772 |
| "Compliant project" / "Konformes Projekt" | about 15,300 |
| Showcase of the tests | about 35,800 |
| 400 piles, or a group of 20 × 20 piles | about 81,700 |
| 40 footings | about 137,400 |

Except for the first, the values were measured before the last corrections of the drawings, which hardly change them. The scene of `demo` is about 0.46 MB as text. The memory of a browser tab was not measured.

**What grows with an input, and where it stops:**

- Piles: up to 400 drawn one by one, beyond that the corner piles with a note.
- Reinforcement: 40 layers with a note. Slip circle: always 12 slices. Flow net: at most 144 × 64 cells on the page, the last 8 nets are kept.
- Soundings: 400 readings of each point, with the smallest and largest values and a note, for example "400 of 5000 readings drawn" / "400 von 5000 Messwerten gezeichnet".
- Footing pairs: all rows up to 64 pairs, then the governing pairs of each footing; at most 64 labels.
- Every further footing, layer, wall or slope adds its own parts, so the scene grows in step with their number. There is no limit of our own for them, only the shared limit on drawn parts.
- **Slow:** 40 footings took 2.6 s for report and scene and 6 s for all diagrams in the test build. The time in the browser was not measured.

The test `the_scene_stays_within_its_vertices_whatever_is_entered` holds every shipped document it knows and nine extreme single numbers below 90,000 vertices and 1 MB of scene text.
