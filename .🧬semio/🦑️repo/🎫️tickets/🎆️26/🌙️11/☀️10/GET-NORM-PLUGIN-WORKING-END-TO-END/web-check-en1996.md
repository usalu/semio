# EN 1996 in the browser: what to check (24 December)

No page was opened. The numbers were calculated by the Rust test `the_edits_of_the_web_page_give_the_listed_rows_and_the_oracle_agrees`, which makes exactly these edits; the rows that the independent Python oracle also has agree with it. All changed rows are in `🧬️schema/🧪️tests/🌍️web-page/🧫️fixtures/🌍️web-edits.tsv`, all changed 3D parts in `🎬️scene/🧪️tests/🌍️web-page/🧫️fixtures/🌍️web-scene.tsv`.

**State of 25 December:** the run of 25 December gave exactly the listed row values. Its drawing differed from the 3D list in two entries (thinner wall: one more cracked zone at the foot; door: the Annex E panel keeps its shape); the list now holds what was drawn. The faults fixed after that run change remedies and drag limits, no value here.

## 1. Open the example

The site opens `loadbearing-wall` ("Load-bearing Clay Wall" / "Tragende Ziegelwand"). It has one wall and one vertical chase.

| Shown | Value |
|---|---|
| Wall | "North load-bearing wall" / "Tragende Nordwand", 5.00 × 2.75 m, 365 mm thick, floor bearing 240 mm |
| Row "Compression N_Ed ≤ Φ·Φ₂·f_d·A" / "Druck N_Ed ≤ Φ·Φ₂·f_d·A" | 8 % |
| Row "Slenderness λ ≤ 27" / "Schlankheit λ ≤ 27" | 21 % |
| Row "Fire resistance tabulated thickness" / "Feuerwiderstand tabellarische Dicke" | 41 % (150 of 365 mm for REI 90) |
| Highest utilisation | 80 % (bed joint thickness) |
| Failing rows | none |

- Of 79 rows, 43 are open ("Unverified basis" / "Ungeprüfte Grundlage"), 35 are information and 1 does not apply. No row passes, because the limits have no confirmed source yet. This is intended.
- 3D view: 27 parts, among them the wall in three zones, the floor bearing, two force arrows, the chase and the project plate. The units and mortar joints are on a layer that is hidden at first.
- Modes: Walls / Wände, Concentrated loads / Einzellasten, Lateral loads / Horizontallasten.

## 2. Make the wall thinner

Walls mode, field "Thickness" / "Dicke": 0.365 → **0.115**.

| Row | Before | After |
|---|---|---|
| Compression N_Ed ≤ Φ·Φ₂·f_d·A / Druck N_Ed ≤ Φ·Φ₂·f_d·A | 8 % | **Fail / Nicht erfüllt**, no resistance left |
| Lateral flexure M_Ed ≤ M_Rd / Plattenbiegung M_Ed ≤ M_Rd | 25 % | **139 %, Fail / Nicht erfüllt** |
| Fire resistance tabulated thickness / Feuerwiderstand tabellarische Dicke | 41 % | **130 %, Fail / Nicht erfüllt** |
| Slenderness λ ≤ 27 / Schlankheit λ ≤ 27 | 21 % | 67 %, still open (the wall is longer than 30 t, so its vertical edges no longer count) |
| Unit is no wider than the wall / Stein ist nicht breiter als die Wand | no row | **Fail / Nicht erfüllt** |

- The last row is correct: the units are still 365 mm wide. "Unit width" / "Steinbreite" has to be changed too.
- 3D view: the wall becomes thin; the wall and its middle zone turn to the failing state.
- The project plate, the chase, the wind load and the fire thickness field must **not** change.

## 3. Move the load away from the wall axis

Undo edit 2 first. Concentrated loads mode, "Declared eccentricities" / "Angesetzte Ausmitten", field "Eccentricity at top" / "Exzentrizität oben": 0.02 → **0.15**.

| Row | Before | After |
|---|---|---|
| Declared eccentricity e ≤ 0.2 t / Angegebene Exzentrizität e ≤ 0,2 t | 27 % | **205 %, Fail / Nicht erfüllt** |
| Compression N_Ed ≤ Φ·Φ₂·f_d·A / Druck N_Ed ≤ Φ·Φ₂·f_d·A | 8 % | **Fail / Nicht erfüllt**, no resistance left |
| Mid-height compression N_Ed ≤ Φ_m·f_d·A / Druck Wandmitte N_Ed ≤ Φ_m·f_d·A | 7 % | 25 %, still open |

- 3D view: the upper force arrow moves outwards and turns to the failing state with the top zone. The wall keeps its size.
- The planned eccentricity (68 % → 175 %), sliding (21 % → 308 %) and the fire load ratio also fail. Lateral flexure rises from 25 % to 60 %. Slenderness and the fire thickness must **not** change.
- **Known, shared by all norms:** without resistance the utilisation is capped at 1,000,000, so the window shows "100000000 %".

## 4. Add a door

Undo edit 3 first. Walls mode, window "Wall elevation" / "Wandansicht", row "＋ Add an opening" / "＋ Öffnung hinzufügen". It adds the opening `o1`, 0.90 × 2.10 m, 0.50 m from the left edge.

| Row | Before | After |
|---|---|---|
| Compression N_Ed ≤ Φ·Φ₂·f_d·A / Druck N_Ed ≤ Φ·Φ₂·f_d·A | 8 % | **16 %**, still open |
| Opening is spanned by a lintel / Öffnung wird von einem Sturz überspannt | no row | open: no lintel is entered |
| Distance of the chase or recess to neighbouring chases and openings / Abstand des Schlitzes oder der Aussparung zu Nachbarschlitzen und Öffnungen | no row | 14 %, still open |
| Lateral flexure M_Ed ≤ M_Rd / Plattenbiegung M_Ed ≤ M_Rd | 25 % | **41 %**, still open |
| Mid-height compression N_Ed ≤ Φ_m·f_d·A / Druck Wandmitte N_Ed ≤ Φ_m·f_d·A | 7 % | **14 %**, still open |
| Two-way bending by yield lines / Zweiachsige Biegung nach Bruchlinientheorie | 16 % | 28 %, still open |

- The load above the door and the wind on it go into the wall beside it. The strip of 0.50 m at the wall end carries the load of 0.95 m: its own width and half of the door. The bending and the compression rows say so and call it an assumption.
- Move the door ("Opening position x" / "Öffnungslage x"): the bending row must never fall below its value without a door (25 %).
- 3D view: the wall, its zones and the units are cut out around the door. Nothing turns to the failing state. The chase stays.
- Slenderness rises from 21 % to 26 %, because the door frees an edge of the wall. The fire thickness must **not** change.

## 5. Open faults, to correct after the delivery

1. **Two eccentricities at the wall head:** the 3D arrow says 165.4 mm, the diagram 160.7 mm. The arrow includes the factor Φ₂ of the floor span, but does not say so.
2. Solved: the general rows M-12, M-13 and M-16 now take the same eccentricities and Φ as the wall check.

## 6. English and German

- Switching the language changes texts only. German uses a decimal comma: 0,365 m.
- The chase rows name the wall by its id `wall-north`. In the version after 28 December the notes on empty loads name them as the editor does, for example "Snow load q_k = 0" / "Schneelast q_k = 0".

## 7. Vertices and memory

| Document | Drawn parts | Vertices |
|---|---|---|
| Opened example | 27 | **25,078** |
| Full showcase, 5 walls | 202 | 119,933 |
| Showcase with one number up to 10,000 times larger or smaller, the worst case (unit height 11 mm) | 199 | **161,061** |
| 1,000 walls | 10,807 | 1,450,128 |

- **Bounded:** 3,000 units and 3,000 bed joints per document, 500 bars per wall, calculation overlays for the first 50 walls. The detail text says when something is left out.
- **Not bounded:** the number of walls. Each further wall adds parts, 72 report rows and 10 diagrams.

| Size as text | Opened example | Showcase | 1,000 walls |
|---|---|---|---|
| Scene | 0.7 MB | 3.0 MB | 28 MB |
| Diagrams | 0.1 MB | 0.5 MB | 80 MB |
| Report rows | 78 | 541 | 72,005 |

- The memory of the program in a tab was **not measured**, so the 512 MiB limit is not proven, least of all for 1,000 walls.

## 8. Corrected, not run yet

- **Unsafe-pattern review (24 December, evening):** the changes and numbers are in `norm-en1996-2026-12-22.md`, last section.
- **Wind on doors and windows (11:15):** it was missing in the bending, the mid-height compression and the general wind rows, so a door lowered them. Each wall strip now also carries half of every adjacent opening, all of it at a wall end; the most loaded strip decides. The yield line panel spans the whole wall. Shear already had the full load.
- A design case with a negative load value stays open; before, it counted as met.
- Remedies name the field ("Increase: …" / "Erhöhen: …") instead of `t_m`.
- Rows of design cases end with a full stop.
- The force arrow no longer shows a utilisation of 199,500,000,000,000 without resistance.
- "Add" never offers an id that is in use; "1 opening" / "1 Öffnung"; the windows show the name of the wall instead of its id. These three are in the editor and the drawing of the elevation; the editor crate could not be checked completely (known false error `shown_in`).
