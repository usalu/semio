# EN 1994 in the browser: what to check (24 December)

Written from a Rust run on the example the page opens. No page was opened.

**Where the numbers come from.** The Rust tests in `🎬️scene/🧪️tests/🌍️web-page` make exactly these edits; the rows before and after are listed in their fixture `🌍️web-edits.tsv`. The independent Python oracle recalculates 23 rows per state and agrees within 0.1 %. Rows marked ° are not in the oracle. State of the tests: section 7.

## 1. Open the example

"Composite Floor Beam" / "Verbundträger Geschossdecke" (`composite-floor-beam`), German annex, fire rating R60.

| Shown | Value |
|---|---|
| Beam label | "Beam B1, HEB300" / "Träger B1, HEB300" |
| Shear connection label | η = 0.65 (η_min = 0.49), 27 of 42 studs |
| Column label | "Column C1, 400 mm" / "Stütze C1, 400 mm"; λ̄ = 0.32, χ = 0.97 |
| Slab label | "Slab S1, h = 140 mm" / "Decke S1, h = 140 mm" |
| Bending of the composite beam, 6.2.1.3 | 178.8 of 976.8 kNm, 0.18 |
| Deflection with creep and shrinkage, 7.3.1 | 11.3 of 26.7 mm, 0.42 |

- No row fails. Nearly all rows are "Unverified basis" / "Ungeprüfte Grundlage": partial factors and clauses are not yet compared with the printed standard. This is intended.
- One row passes: the natural frequency of beam B1, 0.32.
- The fire check of the column is the row "Tabulated data of composite columns" / "Tabellarische Daten von Verbundstützen". It is open without a number and says why: Table 4.7 covers an outer size of at least 25 times the wall, and 400 mm / 20 mm is 20 (field wallThicknessM). The row of the simple calculation model does not apply and points to it. (Web states before this change show the calculation row as "— 0.000 / 0.000".)
- Modes: Beams / Träger, Shear connection / Verdübelung, Slabs / Decken. The column has no mode of its own; it is in the outliner and the 3D view.

## 2. Longer beam

Beams mode, select beam B1, field "Span" / "Spannweite": 8 → **11** m.

| Row | Before | After |
|---|---|---|
| Minimum degree of shear connection / Mindestverdübelungsgrad | 0.76, Unverified basis | **1.51, Fail / Nicht erfüllt** (η 0.38, required 0.58) |
| Composite plastic bending resistance / Plastische Verbund-Biegetragfähigkeit | 0.18 | 0.36 |
| SLS deflection with creep and shrinkage / Durchbiegung GZG mit Kriechen und Schwinden | 0.42 | 0.80 |
| Vertical shear resistance / Querkrafttragfähigkeit | 0.10 | 0.13 |

- Must change in 3D: the beam is drawn 11 m long, with its slab, sheeting and loads, in the failing style.
- Must **not** change: the studs keep their places (they are entries of their own, which is why the connection fails), column C1, slab S1 and the design case.
- The design case "Natural frequency of beam B1" keeps its own span of 8 m. It does not follow the beam.

## 3. Thinner fire board

Document field "Fire insulation thickness" / "Brandschutzdämmstärke": 0.025 → **0.010** m.

| Row | Before | After |
|---|---|---|
| Tabulated fire insulation thickness / Tabellarische Brandschutzdämmstärke ° | 0.72, Unverified basis | **1.80, Fail / Nicht erfüllt** (10 mm, required 18 mm) |
| Critical temperature method / Kritische-Temperatur-Verfahren ° | 0.32 | 0.67 (steel 177 → 376 °C, critical 561 °C; a web state from before the fire correction of 24 December shows 0.31 with 174 or 175 °C, and 373 °C) |

- Must change in 3D: beam B1 turns to the failing style and its fire colours get hotter.
- Must **not** change: every shape. The bending resistance in fire stays 0.08, because steel keeps its full strength up to 400 °C.

## 4. Longer slab

Slabs mode, select slab S1, field "Span" / "Spannweite": 3 → **5** m.

| Row | Before | After |
|---|---|---|
| Sheeting as formwork at construction stage / Profilblech als Schalung im Bauzustand | 0.77 | **5.80, Fail / Nicht erfüllt** |
| Composite slab serviceability and detailing / Verbunddecke Gebrauchstauglichkeit und Konstruktion | 0.59 | **1.51, Fail / Nicht erfüllt** |
| Composite slab longitudinal shear (m–k) / Längsschub Verbunddecke (m–k) | 0.33 | 0.83 |

(Web states before 25 December have 1.0 mm sheeting and show 0.92 → 4.26, 0.59 → 1.67 and 0.38 → 0.96.)

- Must change in 3D: slab S1 is drawn 5 m long, slab and sheeting in the failing style.
- Must **not** change: beam B1, column C1 and the design case.

Undo brings every number back in all three cases.

## 5. English and German

- Switching the language changes texts only. German uses a decimal comma: 0,65.
- No label, diagram title or row shows `beam-B1`, `col-C1` or `slab-S1`.
- The grips that move and turn a member still do: "Move along X (beam-B1)" / "Entlang X verschieben (beam-B1)". They come from shared code (`🧰️projection-kit/🕹️handle-kit`).
- Two more exceptions: loads show the name of their row (G-steel, Q-office) in both languages, and rows about missing entries name the field on purpose (for example `lengthM`).
- "case-frequency C94-09" at the design case comes from shared code and is being fixed there.
- Shear connection mode, "Add stud" / "Dübel … hinzufügen": the new stud always lies on the beam. Undo of a removed stud reads "Kopfbolzendübel … entfernen".

## 6. Vertices and memory

| Document | Drawn parts | Vertices | Scene data |
|---|---|---|---|
| Composite Floor Beam (opens) | 113 | 56,077 | 0.2 MB |
| Composite Floor Beam, failing | 53 | 47,330 | 0.1 MB |
| Composite Bridge Girder | 219 | 61,811 | 0.4 MB |
| Full showcase, the largest | 697 | **376,449** | 1.6 MB |
| Extreme: 5,000 studs, 1,000 m spans, 0.1 mm bar spacing | 2,055 | 369,768 | 2.8 MB |

- The showcase needs about 12 MB of graphics buffers (estimate). 202,858 of its vertices are load arrows, drawn by shared code; the studs are 47,520.
- The memory of the whole program in a tab was **not measured**.
- Bounded per beam: 2,000 studs, 400 bars per row, 220 ribs, 12 slip arrows, 12 lanes. When studs are left out, the stud diagrams say "shows 2000 of 5000" / "zeigt 2000 von 5000".
- Memory still grows with the number of beams, columns and slabs, in step with the document.

## 7. Known fault and state of the tests

- **Do not enter 25 for the fire board in the web state of 24 December, 10:56.** The field is in metres; from about 2 m on (estimate; tested at 25 m) that state shows a huge negative utilisation in the critical temperature row. It stays "Unverified basis". The sources written afterwards keep the temperature from falling, and above 0.2 m they leave the three fire rows open and ask whether millimetres were meant. That change has not been compiled or tested yet.
- Tests of the scene, 24 December: 77 passed, 4 failed. Confirmed there: what each edit redraws and what it leaves alone, the vertices, the bounds, the emptied document. The failures: the golden scene, the drag time (does not count), the shared grip names above, and the row list, which was still empty when the run copied the sources.
- The rows and numbers in sections 1 to 4 come from the earlier probe with the same edits. The oracle agreed with them in a separate check. The automatic comparison with the finished list has not run yet.
