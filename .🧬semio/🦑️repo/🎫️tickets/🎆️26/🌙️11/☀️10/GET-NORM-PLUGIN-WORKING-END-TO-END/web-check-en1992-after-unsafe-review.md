# EN 1992 (concrete) in the browser: what to check (24 December)

**For the next site only.** These numbers belong to the code after the review for results on the unsafe side (24 December, evening). The site delivered on 24 December was built before it: use `web-check-en1992.md` there.

Written from the sources and the independent Python oracle. No page was opened and nothing was built.

**Where the numbers come from.** Every utilisation is from `🔮️oracles/🚦️check-outcome/🐍️.py` on the example file, run with 6000 concrete strips. The Rust test `the_edits_of_the_web_page_give_the_recorded_numbers` makes the same three edits and compares them (relative 1e-6); it has not been run yet. Numbers are utilisations (1.000 = limit); German shows a decimal comma.

## 1. Open the example

The site configuration (`🏢️semio-tech/🎡️play/🔨️modules/🧩️runtime/🔣️.json`) opens `compliant-office-frame`, "Compliant Office Frame" / "Konformes Bürotragwerk": Beam B1, Column C1, Flat slab S1 and anchor anc-1. A new EN 1992 file is a slightly different document with the same title, so open the example.

- No row of the oracle fails. Rows that are met stay open: "Unverified basis" / "Ungeprüfte Grundlage". This is intended.
- The fire row of the axis distance of Beam B1 stands exactly at 1.000.
- Modes: Sections / Querschnitte (opens first), Members / Bauteile, Serviceability / Gebrauchstauglichkeit.

| Row of Beam B1 (EN / DE) | Utilisation | Status |
|---|---|---|
| Bending with axial force / Biegung mit Normalkraft | 0.702 | open |
| Shear resistance / Querkrafttragfähigkeit | 0.309 | open |
| Torsion steel, tension chord / Torsionslängsbewehrung im Zuggurt | 0.905 | open |
| SLS concrete stress / GZG Betondruckspannung | 0.841 | open |
| Crack width / Rissbreite | 0.325 | open |
| Deflection along the span / Durchbiegung entlang der Spannweite | 0.583 | open |
| Span-to-depth limit / Biegeschlankheit l/d | 0.904 | open |
| Anchorage length / Verankerungslänge (bot) | 0.947 | open |

## 2. How to edit

Select "Beam B1" / "Träger B1" (outliner or 3D view) and use the properties window on the left. Lengths are shown in mm. Each edit starts from the fresh example (undo in between). Only Beam B1 rows change; Column C1, Flat slab S1 and the anchor keep every number.

## 3. Longer span

Field "Span l" / "Spannweite l": 6000 → **7500** mm.

| Row (EN / DE) | Before | After | Status after |
|---|---|---|---|
| Bending with axial force / Biegung mit Normalkraft | 0.702 | 1.033 | **Fail** |
| SLS concrete stress / GZG Betondruckspannung | 0.841 | 1.241 | **Fail** |
| Torsion steel, tension chord / Torsionslängsbewehrung im Zuggurt | 0.905 | 1.236 | **Fail** |
| Span-to-depth limit / Biegeschlankheit l/d | 0.904 | 1.211 | **Fail** |
| Shear resistance / Querkrafttragfähigkeit | 0.309 | 0.373 | open |
| Accidental bending ACC-6.11 / Außergewöhnliche Biegung ACC-6.11 | 0.420 | 0.565 | open |
| Crack width / Rissbreite | 0.325 | 0.559 | open |
| Deflection along the span / Durchbiegung entlang der Spannweite | 0.583 | 0.998 | open |
| SLS steel stress / GZG Stahlspannung | 0.527 | 0.777 | open |
| Quasi-permanent concrete stress / Quasi-ständige Betondruckspannung | 0.642 | 0.973 | open |
| Torsion links / Torsionsbügel | 0.260 | 0.287 | open |
| Combined torsion and shear / Torsion und Querkraft kombiniert | 0.512 | 0.561 | open |

- 3D view must change: the beam is 7.5 m long with its bars, cover and supports; the link label reads "13 of 50 links drawn" / "13 von 50 Bügeln gezeichnet" instead of "14 of 40" / "14 von 40"; the beam's colour turns to the failing state. Column C1 and Flat slab S1 move 1.5 m along x to make room.
- Must not change: their size, the beam cross-section, the bar count, the anchor's position.
- The deflected shape is always drawn at 6 % of the span, so its size does not show the larger deflection.

## 4. Fewer bottom bars

"Longitudinal bars" / "Längsbewehrung", entry "bot", field "Bar count" / "Stabanzahl": 5 → **3**. The Sections mode also offers this as a button, "bot: 5 → 4 bars" / "bot: 5 → 4 Stäbe" (press twice).

| Row (EN / DE) | Before | After | Status after |
|---|---|---|---|
| Bending with axial force / Biegung mit Normalkraft | 0.702 | 1.112 | **Fail** |
| SLS concrete stress / GZG Betondruckspannung | 0.841 | 1.020 | **Fail** |
| Torsion steel, tension chord / Torsionslängsbewehrung im Zuggurt | 0.905 | 1.450 | **Fail** |
| Accidental bending ACC-6.11 / Außergewöhnliche Biegung ACC-6.11 | 0.420 | 0.662 | open |
| Minimum reinforcement / Mindestbewehrung | 0.129 | 0.215 | open |
| Maximum reinforcement / Höchstbewehrung | 0.262 | 0.157 | open |
| Crack width / Rissbreite | 0.325 | 0.679 | open |
| Deflection along the span / Durchbiegung entlang der Spannweite | 0.583 | 0.712 | open |
| SLS steel stress / GZG Stahlspannung | 0.527 | 0.861 | open |
| Quasi-permanent concrete stress / Quasi-ständige Betondruckspannung | 0.642 | 0.778 | open |
| Anchorage length / Verankerungslänge (bot) | 0.947 | 0.841 | open |
| Lap length / Übergreifungslänge (bot) | 0.853 | 0.757 | open |
| Span-to-depth limit / Biegeschlankheit l/d | 0.904 | 0.771 | open |

- "SLS concrete stress" is over the limit by little (1.020). It must still read Fail.
- 3D view must change: three bottom bars instead of five, spread over the width; the failing colour. Must not change: beam size, top bars, links, the other members.

## 5. Weaker concrete

Field "Concrete grade" / "Betonklasse": "c30 — C30/37" → **"c12 — C12/15"**.

| Row (EN / DE) | Before | After | Status after |
|---|---|---|---|
| SLS concrete stress / GZG Betondruckspannung | 0.841 | 1.941 | **Fail** |
| Quasi-permanent concrete stress / Quasi-ständige Betondruckspannung | 0.642 | 1.481 | **Fail** |
| Anchorage length / Verankerungslänge (bot) | 0.947 | 1.722 | **Fail** |
| Lap length / Übergreifungslänge (bot) | 0.853 | 1.550 | **Fail** |
| Anchorage length / Verankerungslänge (top) | 0.801 | 1.456 | **Fail** |
| Lap length / Übergreifungslänge (top) | 0.667 | 1.213 | **Fail** |
| Bending with axial force / Biegung mit Normalkraft | 0.702 | 0.861 | open |
| Shear resistance / Querkrafttragfähigkeit | 0.309 | 0.450 | open |
| Accidental bending ACC-6.11 / Außergewöhnliche Biegung ACC-6.11 | 0.420 | 0.521 | open |
| Minimum reinforcement / Mindestbewehrung | 0.129 | 0.111 | open |
| Crack width / Rissbreite | 0.325 | 0.380 | open |
| Deflection along the span / Durchbiegung entlang der Spannweite | 0.583 | 0.674 | open |
| SLS steel stress / GZG Stahlspannung | 0.527 | 0.531 | open |
| Torsion resistance / Torsionstragfähigkeit | 0.166 | 0.415 | open |
| Torsion links / Torsionsbügel | 0.260 | 0.475 | open |
| Torsion steel, tension chord / Torsionslängsbewehrung im Zuggurt | 0.905 | 1.001 | **Fail** |
| Torsion steel, compression chord / Torsionslängsbewehrung im Druckgurt | 0.792 | 0.544 | open |
| Combined torsion and shear / Torsion und Querkraft kombiniert | 0.512 | 0.978 | open |
| Span-to-depth limit / Biegeschlankheit l/d | 0.904 | 1.071 | **Fail** |

- Also expected: "Minimum concrete class for the exposure" / "Mindestbetonfestigkeitsklasse für die Expositionsklasse" fails (C12/15 is too weak for XC3). The oracle has no such row, so it is not in the test and no number is given here.
- 3D view must change: all bars of Beam B1 get hooked ends (their anchorage fails) and the failing colour. Must not change: any size or position; Column C1 stays C30/37.

**Undo** after each edit brings every number, the status and the drawing back.

## 6. Read with a visitor's eyes (most serious first)

1. Two documents under one title, "Office frame RC assessment": the example and a new file differ (anchor actions: `🧬️schema/📸️snapshot/🦀️.rs:248` onwards against the asset `🗣️.dsl.semio:24`; steel Y1860S7 f_p0,1k 1600 against 1700 N/mm²: snapshot `🦀️.rs:104` against asset line 15; category of the dead load "self-weight" against "office"). Fix: make both the same document.
2. German support names end in English words, "Lager start", "Lager end", "Lager base": `🎬️scene/🏛️members/🦀️.rs:439`. Proposed: "Lager Anfang", "Lager Ende", "Lager Fußpunkt".
3. English load descriptions show the internal keys "line", "point", "moment": `🏛️members/🦀️.rs:469`. Proposed: "line load", "point load", "moment".
4. Buttons and lists show raw layer ids "bot", "top": `✏️editor/🎭️modes/✏️edit/🪟️windows/🖐️signature/🦀️.rs:74-112`. Proposed: "Bottom layer" / "Untere Lage", "Top layer" / "Obere Lage".
5. Reference lists show ids before names, "c30 — C30/37": `🧰️entity-editing/🧭️interaction-topology/🌲️rows/🦀️.rs:28` (shared). Proposed: the name alone.
6. A refused input is named in the 3D description as a raw path, `members[id=…]…`: `🎬️scene/🦀️.rs:108-112`. Proposed: member name and field label.
7. Explanations name combinations by internal codes such as "ACC-6.11-A-impact-W": `⚖️checks/🧮️design-effects/🦀️.rs:211,231`. Proposed: "accidental: A-impact with W" / "außergewöhnlich: A-impact mit W".
8. The document title is English in the German view (asset line 2). Proposed: give the title in the file in the user's language, or accept it as entered data.

No dead button was found by reading; no button was pressed.

## 7. Largest size

Largest number of vertices: 226,367 in 1,043 solids (the full showcase; measured by the Rust scene on 24 December). The example the site opens has 44,051 vertices in 152 solids. One prestressed beam with every count at its limit has 167,383 vertices in 276 solids; the full showcase with every count at its limit was not measured to the end.

What grows with an input, and its bound:

| Grows with | Bound |
|---|---|
| Bars of a layer (count) | 200 drawn, `🧱️foundation/🧱️reinforcement/🦀️.rs:117`; input at most 1000, `🧾️input-bounds/🦀️.rs:10` |
| Lapped pieces (span, lap) | 50 per bar, 400 per layer, `🧱️reinforcement/🦀️.rs:120,123` |
| Links (span / spacing) | 1024 drawn per group, `🧊️viewport3d/🧱️parts/🦀️.rs:32` |
| Studs of a rail | input at most 100, `🧾️input-bounds/🦀️.rs:11` |
| Lengths | at most 1000 m, `🧾️input-bounds/🦀️.rs:9` |
| Crack lines in the diagram | 40, `🎬️scene/📈️diagrams/🪨️crack-pattern/🦀️.rs:12` |
| Members, anchors, cases, explicit bars, openings, stud rails | **not bounded** in the document; the 3D view draws at most 20,000 parts on desktop, 8,000 tablet, 3,000 phone, `🧊️viewport3d/🎚️config/🦀️.rs:172-174` (shared) |

The memory of the diagrams with many members was not examined.
