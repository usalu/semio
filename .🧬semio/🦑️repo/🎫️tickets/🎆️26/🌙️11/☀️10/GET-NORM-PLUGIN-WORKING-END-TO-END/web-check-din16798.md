# DIN EN 16798 in the browser: what to check (24 December)

No page was opened. The numbers come from the Rust test `the_edits_of_the_web_page_give_the_recorded_numbers`, which makes exactly these edits and compares them with `🎬️scene/🧪️tests/🧫️fixtures/🌍️web-edits.tsv`.

## 1. Open the example

The site opens `compliant-office` ("Compliant office" / "Konformes Büro"). A new document is the same.

| Shown | Value |
|---|---|
| Room | "Open office" / "Großraumbüro", 200 m², 20 persons, category II |
| Row "Method 1 perceived air quality: outdoor air in m³/h" / "Methode 1 empfundene Luftqualität: Außenluft in m³/h" | supplied 1008, required 1008 m³/h, 100 % |
| Ventilation calculator, categories I to IV | category II: n·q_p 504 + A·q_a 504 = 1008 m³/h |
| Failing rows | none |

- Most rows are open: "Unverified basis" / "Ungeprüfte Grundlage" (40 of 53). The limits have no confirmed source yet, and the inspection records are empty. This is intended.
- 3D view: one translucent room (20 × 10 × 3 m), one ventilation box in front of it (2.0 × 2 × 1.5 m) and the project plate.
- Modes: Rooms / Räume, Comfort / Behaglichkeit, Ventilation / Lüftung.

## 2. Make the room larger

Rooms mode, open the room, field "Floor area" / "Fußbodenfläche": 200 → **250**.

| Row | Before | After |
|---|---|---|
| Method 1 perceived air quality: outdoor air in m³/h / Methode 1 empfundene Luftqualität: Außenluft in m³/h | 1008 of 1008 m³/h, Unverified basis / Ungeprüfte Grundlage | 1008 of **1134** m³/h, 112 %, **Fail / Nicht erfüllt** |

- 3D view: the room grows from 20 to **25 m** in length and turns to the failing state. The ventilation box does not change.
- CO₂, temperatures and noise must **not** change.
- The row offers 1134 m³/h; the button line reads "1008.000 → ≥ 1134.000" / "1008,000 → ≥ 1134,000" without a unit. **"1/h" must appear at no flow**; only the airtightness n₅₀ is an air change rate.
- Applying it settles the room, and now the **ventilation system fails**: row "Design outdoor-air capacity in m³/h" / "Auslegungs-Außenluftkapazität in m³/h", 1134 needed, 1008 available. This is correct: the unit is now too small. Its remedy (1134) leaves no failing row.

## 3. Ask for category I

Rooms mode, field "Comfort category" / "Komfortkategorie": II → **I**. Undo edit 2 first.

| Row | Before | After |
|---|---|---|
| Method 1 perceived air quality: outdoor air in m³/h / Methode 1 empfundene Luftqualität: Außenluft in m³/h | 1008 of 1008 m³/h | 1008 of **1440** m³/h, 143 %, **Fail / Nicht erfüllt** |
| CO₂ above outdoor / CO₂ über Außenluft | 500 of 550 ppm | 500 of **350** ppm, **Fail / Nicht erfüllt** |
| Indoor building-services noise / Anlagenbedingter Innengeräuschpegel | 34 of 35 dB(A) | 34 of **30** dB(A), **Fail / Nicht erfüllt** |

- The room moves to the list "Category I – high expectation" / "Kategorie I – hohe Erwartung".
- 3D view: the room changes its colour (category II aluminium, category I glass), its label and the legend say category I, and it shows the failing state. **Its size stays.**
- The summer limit drops from 26.0 to 25.5 °C; 24.5 °C still keeps it.

## 4. A warmer summer

Comfort mode, field "Summer operative temperature" / "Operative Sommertemperatur": 24.5 → **27**. Undo edit 3 first.

| Row | Before | After |
|---|---|---|
| Summer design temperature / Auslegungstemperatur Sommer | 24.5 of 26.0 °C | **27.0** of 26.0 °C, **Fail / Nicht erfüllt** |
| Summer PMV (ISO 7730) / Sommer-PMV (ISO 7730) | 0.099 of 0.5 | **0.646**, **Fail / Nicht erfüllt** |
| Summer PPD (ISO 7730) / Sommer-PPD (ISO 7730) | 5.2 of 10 % | **13.8 %**, **Fail / Nicht erfüllt** |

- The summer marker moves up in both diagrams. The winter rows and the ventilation must **not** change.
- "Draught rate" / "Zugluftrate" loses its number (6.9 % before) and stays open: its equation ends at 26 °C.
- 3D view: only the failing state of the room. Size and colour stay.
- The adaptive diagram says that its bands do not decide for this room. This is right for the fixed model.

## 5. English and German

- Switching the language changes texts only. German uses a decimal comma: 24,5 °C; 0,646.
- "Großraumbüro" must stand in all three windows, in the 3D view and in the diagrams. The outliner and the name field show the stored name "Open office".
- No `zone-office`, `vent-central`, `central_mech` or `fixed_hvac` in the 3D view or in a diagram title. The identifier fields show the ids on purpose.

## 6. Hourly values

- With a room selected, the properties window shows "Hourly comfort evidence" / "Stundennachweis zum Raumklima" with the text "No hourly evidence recorded. A year of hourly values cannot be entered here yet." / "Kein Stundennachweis erfasst. Ein Jahr mit Stundenwerten lässt sich hier noch nicht eingeben."
- There must be **no** button "Import hourly evidence" / "Stundennachweis importieren" and no field for pasted JSON. If they appear, the site was built without `din16798-no-hourly-paste.patch`.
- With the German annex and the model "Adaptive" / "Adaptiv", the row "Hourly room temperature" / "Stündliche Raumtemperatur" therefore stays open for every visitor.

## 7. Vertices and memory

| Document | Drawn parts | Vertices |
|---|---|---|
| All three examples | 3 | **72** |
| Each further room or system | 1 | 24 |

- Extreme sizes add no vertex. The room is drawn between 2 and 30 m, the ventilation box between 1 and 12 m.
- **8,760 hourly values** are one report row. They add no diagram, no point and no vertex, and take about 210 kB per room (estimate: three numbers per hour).
- One room has five diagrams of fixed size. They grow in step with the number of rooms.
- The capacity diagram draws at most 64 systems, those with the highest utilisation, and says so in its title: "(64 of 300 systems shown)" / "(64 von 300 Anlagen gezeigt)".
- The 512 MiB limit was not measured for this norm.
- Tests: `every_shipped_example_has_72_vertices_and_a_room_adds_24`, `the_capacity_diagram_is_bounded_and_says_so_in_its_title`, `no_entered_value_sizes_the_work_or_the_drawing`.

## From the next version on (not in the site of 24 December)

- Properties, nothing selected: no row `envelopePressureTest`, `siteWind` or `steadyPressure`. The three editors "Envelope pressure test", "Site wind evidence" and "Steady zone airflow condition" / "Gebäudehüllen-Druckprüfung", "Standortwindnachweis" and "Stationärer Lüftungszustand der Zone" stand below the tree.
- Checks, "Ductwork leakage" / "Kanalnetzleckage": measured value and limit in m³/(m²h), no longer 0.000.
