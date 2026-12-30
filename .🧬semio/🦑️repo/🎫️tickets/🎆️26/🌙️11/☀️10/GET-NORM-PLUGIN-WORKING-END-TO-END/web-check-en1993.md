# EN 1993 (steel) in the browser: what to check (24 December)

No page was opened; the texts come from the sources, the numbers from the Rust evaluation. They are fixed by the test `the_edits_of_the_web_page_give_the_stated_numbers` (scene crate), which makes exactly these edits on the stored example. The report prints utilisations rounded, so the last digit may differ.

## 1. Open the example

"HEB 240" beam-column with one bolted joint and one part each for the other sections of the standard (silo wall, tie, pile, crane runway, tower leg, fire, fatigue). A new document shows the same beam and the same numbers in the tables below.

| Shown | Value |
|---|---|
| Beam-column B1, HEB 240, S355 | 4.00 m, restraints every 2.00 m |
| Rows | 58: 1 Pass, 46 Unverified basis / Ungeprüfte Grundlage, 3 Info / Hinweis, 8 Not applicable / Nicht anwendbar, **no failure** |
| Worst utilisation in the description of the view | 100 % |
| 3D view | 40 parts |

- The report does not comply although nothing fails: rows whose table values nobody has confirmed stay open. This is intended.
- The 100 % is probably the row "Strength against Table 3.1" / "Festigkeit gegenüber Tabelle 3.1": the entered strength is exactly the table value. It is no overload.
- Modes: Members / Bauteile, Connections / Anschlüsse, Stability / Stabilität.

## 2. Raise the bending moment

Members mode, load action `act-b1-g` of the permanent load, moment M_y: 40 → **200 kNm**.

| Row | Before | After |
|---|---|---|
| "SLS deflection" / "Verformung GZG" | 0.303, Pass / Erfüllt | 1.149, **Fail / Nicht erfüllt** |
| "Lateral-torsional buckling" / "Biegedrillknicken" | 0.248, open | 0.917, open |
| "Lateral-torsional buckling in fire" / "Biegedrillknicken im Brandfall" | 0.292, open | 1.080, **Fail / Nicht erfüllt** |
| "Bolt shear" / "Schraubenschub" | 0.201 | 0.201, must not change |

- 3D view: the moment arrow of this load grows and the beam changes to the failing colour. The beam keeps its shape; bolts stay.

## 3. Lengthen the beam

Members mode, B1, "Length L" / "Länge L": 4 → **8 m**.

| Row | Before | After |
|---|---|---|
| "SLS deflection" / "Verformung GZG" | 0.303 | 0.606, still Pass / Erfüllt |
| "Flexural buckling" / "Biegeknicken" | 0.094 | 0.094, must not change |
| "Lateral-torsional buckling" / "Biegedrillknicken" | 0.248 | 0.248, must not change |

- **Unchanged buckling rows are not a fault:** buckling lengths and the distance of the restraints are entries of their own, and so are the internal forces.
- 3D view: the beam becomes 8 m long, two restraints appear, and the joint moves with the beam end. The silo stays as it is.

## 4. Remove a bolt row

Connections mode, joint J1, "Bolt rows" / "Schraubenreihen": 2 → **1**.

| Row | Before | After |
|---|---|---|
| "Bolt shear" / "Schraubenschub" | 0.201 | 0.401 |
| "Bolt bearing" / "Lochleibung" | 0.188 | 0.375 |
| "Block tearing of the bolted plate" / "Blockversagen des geschraubten Blechs" | 0.178 | 0.282 |
| "SLS deflection" / "Verformung GZG" | 0.303 | 0.303, must not change |

- 3D view: two bolts instead of four, a shorter plate, and the 30° spread area behind the bolts disappears, because it needs two rows. The beam stays.

## 5. English and German

- Switching the language changes texts only. German uses the decimal comma: 0,303; 1,149.
- Look for leftovers: no `bolted`, `RolledI` or `R60` alone. The fire class reads "60 minutes (R60)" / "60 Minuten (R60)".

## 6. Vertices and memory

| Document | Parts | Vertices | Peak of the whole test process |
|---|---|---|---|
| HEB 240 (opens) | 40 | 6,224 | not measured alone |
| Full showcase, the largest example | 288 | 45,638 | 63 MB |
| All extremes at once | up to 5,000 | up to 600,000 | 61 MB |
| 1,000 members | 4,024 | 697,431 | 192 MB |

- Measured natively (64 bit), with report, stores, scene, all meshes, all diagrams and one edit. **Not contained:** the compiled program itself and the memory of the page and the graphics card.
- What holds most: in the examples, a short peak of 16 MiB while the report is calculated; afterwards 7 MiB remain. With 1,000 members the diagrams hold most (51 MiB), then report and stores (28), scene (28) and meshes (25).
- What grows with an input: the number of rows only. Lengths, spacings and counts are limited: 64 restraints for the buckling shape, 100 bolts or fasteners per group, 200 silo rings, 40 stiffeners. The description of the part then says, for example, "only 100 of 200 bolts drawn" / "nur 100 von 200 Schrauben gezeichnet".
