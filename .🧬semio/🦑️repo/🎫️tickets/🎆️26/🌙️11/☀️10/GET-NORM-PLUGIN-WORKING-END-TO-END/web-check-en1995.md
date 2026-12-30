# EN 1995 in the browser: what to check (24 December)

**Where the numbers come from.** All utilisations are from the independent Python oracle, rounded to three digits. How far Rust confirms them:

| Numbers | Rust |
|---|---|
| Opened example and span edit | equal to the oracle (test run of 24 Dec, before the two-bolt fix, which does not touch them) |
| Bolt edit | equal: **1.491** (run of the delivered state, 24 December, 20:35) |
| Fire edit | equal: **1.131** (same run) |
| 3D view after all three edits | tests passed |

No page was opened. The tests are in `🎬️scene/🧪️tests/🌍️web-page`.

## 1. Open the example

"Compliant Glulam Floor Beam" / "Nachweisfähiger BSH-Deckenträger" (`glulam-floor-beam`), German annex. A **new** document is the same beam with the EN annex and gives other numbers, so first look at the field for the national annex. The site configuration was not found; the example is assumed.

| Row | Utilisation, German annex | EN annex |
|---|---|---|
| Bending stress / Biegespannung | 0.257 | 0.247 |
| Shear stress / Schubspannung | 0.240 | 0.246 |
| Compression perpendicular / Druck quer zur Faser | 0.203 | 0.195 |
| Final deflection / Endverformung | 0.204 | 0.255 |
| Floor fundamental frequency / Eigenfrequenz Decke | 0.285 | 0.380 |
| Dowel-type connection (Johansen EYM) / Stiftförmige Verbindung (Johansen) | 0.799 | 0.799 |
| End distance a₃,t / Hirnholzabstand a₃,t | 0.875 | 0.875 |

- No row fails. Rows are "Unverified basis" / "Ungeprüfte Grundlage", because factors and clauses are not yet compared with the printed standard. This is intended.
- 3D view: the beam (5.00 m, 200 × 400 mm) with two supports and three lateral restraints, a joint with 8 bolts beside it, and one design case.
- Modes: Members / Bauteile, Connections / Verbindungen, Fire / Brand.

## 2. Make the beam longer

Members mode, select the beam, field "Span L" / "Spannweite L": 5 → **10** m.

| Row | Before | After |
|---|---|---|
| Bending stress / Biegespannung | 0.257 | 1.029, **Fail / Nicht erfüllt** |
| Final deflection / Endverformung | 0.204 | 1.505, **Fail / Nicht erfüllt** |
| Floor fundamental frequency / Eigenfrequenz Decke | 0.285 | 1.141, **Fail / Nicht erfüllt** |
| Shear stress / Schubspannung | 0.240 | 0.480 |
| Compression perpendicular / Druck quer zur Faser | 0.203 | 0.406 |
| Floor unit-impulse velocity / Einheitsimpuls-Geschwindigkeit Decke | 0.005 | the row disappears |

- The velocity check only applies from 8 Hz. The frequency row now says so: "special investigation" / "besondere Untersuchung".
- With the EN annex: bending 0.989 (no failure), deflection 1.881, frequency 1.522.
- 3D view must change: the beam is twice as long and in the failing style, six restraints instead of three.
- 3D view must **not** change: the bolted joint and the design case.

## 3. Take out half the bolts

Connections mode, field "Number of fasteners" / "Anzahl Verbindungsmittel": 8 → **4** (two rows stay).

| Row | Before | After |
|---|---|---|
| Dowel-type connection (Johansen EYM) / Stiftförmige Verbindung (Johansen) | 0.799 | **1.491**, **Fail / Nicht erfüllt** |

- If the page shows 1.213, the core was built without the two-bolt fix.
- 3D view must change: four bolts, the joint 282 mm long instead of 462 mm, in the failing style. The beam stays.
- The fastener window and the 3D view show the same number of bolts and the same a₂ = 48 mm.
- With 9 bolts nothing changes: the ninth does not fill a row, is neither counted nor drawn, and both the row and the drawing say so.

## 4. Let it burn

Fire mode, field "Fire duration" / "Branddauer" (in seconds): 0 → **5400** (90 minutes).

| Row | Before | After |
|---|---|---|
| Fire residual bending / Brand Restbiegetragfähigkeit | not there | 1.131, **Fail / Nicht erfüllt** |

- 3D view must change: the section shrinks to 60 × 260 mm inside a char layer, the beam takes the failing style, and the track "Fire exposure time" / "Branddauer" appears. The joint stays.
- The charred section in the window has the same depth, 70 mm, on all four sides.
- Before the edit the window says "no fire duration is entered" / "keine Branddauer eingegeben".

Undo brings every number back.

## 5. English and German

- German uses the decimal comma, also in "Ø 12,0 mm" and in the catalogue formulas (0,082).
- Known and not fixed: the example joint is called "Schraubverbund am Auflager" although it has bolts; the better name is "Bolzengruppe". The name is stored in many examples and changes with the next golden run.

## 6. Size of the drawing

- Largest drawing found: **85,573 vertices** in 179 parts, for the full showcase with 80,000 bolts entered. A joint draws at most 2,000 fasteners and says how many it leaves out.
- Tested by making each number of the showcase 10,000 times larger and smaller, one at a time; not all together.
- The drawing still grows with the number of members, joints and design cases. A member with a fire duration adds 27 parts.
- Memory in the tab was not measured.
