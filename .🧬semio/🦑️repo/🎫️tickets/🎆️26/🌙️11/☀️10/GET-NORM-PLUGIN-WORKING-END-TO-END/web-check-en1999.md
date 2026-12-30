# EN 1999 in the browser: what to check (24 December)

**Where the numbers come from.** All utilisations come from the independent Python oracle (`🔮️oracles/⚖️compliance/🐍️.py --web-edits`, no deviation). The Rust tests `the_edits_of_the_web_page_give_the_neutral_numbers` and `the_oracle_confirms_the_edits_of_the_web_page` make exactly these edits. **They compile but have not run yet**: both test runs were ended from outside before 11:00. No page was opened. What is said about the 3D view was read from the source, not measured.

## 1. Open the example

The site opens `aluminium-roof-purlin`: a purlin `purlin-1` (I section, 5 m, EN AW-6082-T6), a round post `post-chs`, a welded connection, a sheet, a shell, a fire case and a fatigue detail.

| Row | Shown title (EN / DE) | Utilisation |
|---|---|---|
| `6.3.3.int.purlin-1` | Member interaction (6.59/6.60) / Bauteilinteraktion (6.59/6.60) | 0.446 |
| `6.3.2.ltb.purlin-1` | lateral-torsional buckling / Biegedrillknicken | 0.415 |
| `6.2.5.m.purlin-1` | bending resistance / Biegung | 0.399 |
| `7.2.defl.purlin-1` | SLS deflection (characteristic) / GZG Durchbiegung (charakteristisch) | 0.777 |
| `1-4.defl.sheet-pass` | deflection of the sheet / Durchbiegung des Blechs | 0.914 |
| `8.6.weld.support-weld` | fillet weld / Kehlnaht | 0.253 |

Titles in lower case are descriptions, not the exact wording.

- No row passes. Rows below 1 are "Unverified basis" / "Ungeprüfte Grundlage", because the partial factors are not confirmed yet. This is intended.
- Modes: Members / Bauteile, HAZ and welds / WEZ und Schweißnähte, Stability / Stabilität.

## 2. Lengthen the purlin

Members mode, select `purlin-1`, field "Member length L" / "Bauteillänge L": 5 → **7** m.

| Row | Before | After |
|---|---|---|
| Deflection, characteristic | 0.777 | **2.103**, above the limit |
| Deflection, quasi-permanent | 0.230 | 0.631 |
| Bending | 0.399 | 0.771 |
| Lateral-torsional buckling | 0.415 | 0.801 |
| Member interaction | 0.446 | 0.833 |
| Member temperature beside the critical temperature | 0.479 | 0.522 |

- 3D view: the purlin gets longer, its far support moves, and 4 lateral restraints are drawn instead of 3.
- Must **not** change: the sheet (0.914), the weld (0.253), the fatigue range (0.848), the post (0.060).

## 3. Take the lateral restraints away

Stability mode, `purlin-1`, field "Unrestrained length L_LT" / "Gabellagerungslänge L_LT": 1.5 → **5** m.

| Row | Before | After |
|---|---|---|
| Lateral-torsional buckling | 0.415 | 0.981 |
| Member interaction | 0.446 | **1.013**, just above the limit |
| Lateral-torsional buckling in fire | 0.111 | 0.226 |

- 3D view: the 3 lateral restraints disappear. The purlin keeps its size.
- Must **not** change: bending (0.399), both deflections (0.777, 0.230), critical temperature (0.479), sheet, weld, post.

## 4. Choose a weaker alloy

Window "Alloy and temper" / "Legierung und Zustand", field "Alloy / temper" / "Legierung / Zustand": EN AW-6082-T6 → **EN AW-6063-T6**.

| Row | Before | After |
|---|---|---|
| Bending | 0.399 | 0.731 |
| Lateral-torsional buckling | 0.415 | 0.731 |
| Member interaction, purlin | 0.446 | 0.791 |
| Member interaction, post | 0.060 | 0.090 |
| Weld | 0.253 | 0.431 |
| Critical temperature | 0.479 | 0.518 |

- 3D view: no size changes, only colours and labels.
- Must **not** change: both deflections (same modulus of elasticity), sheet, fatigue range.

Undo brings every number back.

## 5. English and German

- Switching the language changes texts only. German uses a decimal comma.
- The same length has one name everywhere: "Unrestrained length L_LT" / "Gabellagerungslänge L_LT".
- Select the post: the window shows one row "Tube wall" / "Rohrwand" with its class, not "0 plates, highest class 0".
- "Add a weld run" is offered only for a section with a plate to weld.

## 6. Vertices and memory: not measured yet

What grows with an input, and its bound in the source:

| Input | Bound | Note shown |
|---|---|---|
| Lateral restraints per member | 12 drawn | yes |
| Buckling half waves of a plate | 12 | yes |
| Ribs of a sheet | 500 | yes |
| Outline grips | 24 | yes |
| Bolts per connection | 30 × 30, above that not drawn | yes |
| Fire duration | upper limit | yes |
| Force arrows per connection (next version) | the 32 most loaded fasteners; until then one arrow per fastener, up to 900 | yes, "forces on the 32 most loaded of 900 fasteners" / "Kräfte an den 32 höchstbelasteten von 900 Verbindungsmitteln" |
| Drawn bolts per group | 128 (shared 3D library) | yes |
| Kept solutions (three stores) | 512 each, emptied when full | not needed |

- Diagrams are made per member, so they should grow in step with the members. The probe that measures this, the vertices, the 900-bolt case and negative utilisations in extreme documents has not run yet.
