# ISO 16757 in the browser: what to check (24 December)

No page was opened. The numbers come from the Rust test `the_edits_of_the_web_page_give_the_recorded_numbers`, which makes exactly these edits and compares them with `🧪️tests/🧫️fixtures/🌍️web-edits/🔣️.json`.

## 1. Open the example

The site opens `demo` ("Conforming catalogue" / "Konformer Katalog"). A new document has the same content.

| Shown | Value |
|---|---|
| Hierarchy: group, class, series, product | Valves / Ventile, Control valve / Regelventil, CV series / CV-Serie, CV-50 |
| Counts in the hierarchy | "1 root class", "1 variant" / "1 Wurzelklasse", "1 Variante" |
| Property sheet: "Nominal diameter [mm]" / "Nennweite [mm]" | CV-50: 50 |
| Property sheet: "Width [mm]" / "Breite [mm]" (from the next build) | CV-50: 150 |
| Body | box / Quader, width 0.15, height 0.2, depth 0.1 m; volume 0.003 m³ |
| Port | port-in, water / Wasser, inlet / Eintritt, facing +x |
| Failing rows | none |

- Most rows say "Info" / "Hinweis": this application only finds that the entries fit together. Rows without a confirmed basis stay "Unverified basis" / "Ungeprüfte Grundlage". Both are intended.
- "Worst utilisation —" / "Größte Ausnutzung —" is right: nothing in this catalogue is compared with a limit.
- 3D view: the solid body (0.15 × 0.20 × 0.10 m), a translucent installation space around it and one small port cube.
- Modes: Catalogue / Katalog, Product / Produkt, Ports / Anschlüsse.

## 2. Make the body wider

Product mode, window "Product geometry" / "Produktgeometrie", "Body dimensions" / "Körpermaße", field "width [m]" / "Breite [m]": 0.15 → **0.3**.

| Row | Before | After |
|---|---|---|
| Closed solid positive volume / Geschlossener Körper mit positivem Volumen | 0.003 m³, Info / Hinweis | **0.006** m³, Info / Hinweis |
| Installation clearance / Einbaufreiraum | 0.050 m | **−0.100** m, still Info / Hinweis |

- 3D view: the body becomes twice as wide and **reaches out of the translucent space**. Space and port do not move.
- The clearance row must **not** fail: ISO 16757-2 §5.3.5 names the space but gives no value. The text says that below 0 the product reaches beyond it.
- A negative width (−0.15) fails, and the row offers 0.15.
- From the next build: the width is bound to the property "Width" (150 mm). After the edit, volume, clearance and the description of the drawing name both values, 0.3 m and 0.15 m, and "Parameter substitution" / "Parameterersetzung" is **open**. The drawing keeps the entered 0.3 m.

## 3. Take away the direction of the port

Ports mode, open "port-in", field "Direction x" / "Richtung x": 1 → **0**. Undo edit 2 first.

| Row | Before | After |
|---|---|---|
| Port position and direction / Anschlussposition und -richtung | length 1, Pass / Erfüllt | length 0, **Fail / Nicht erfüllt** |
| Text of the 3D view: worst utilisation / größte Ausnutzung | — | **100 %** |

- 3D view: nothing moves. Body and installation space turn to the failing state, the port cube keeps its colour. The port shows "–" instead of "+x".

## 4. A diameter the dictionary does not allow

Catalogue mode, select product CV-50; properties window, variant "variant-50", property value, "Numeric value" / "Numerischer Wert": 50 → **400**. Undo edit 3 first.

| Row | Before | After |
|---|---|---|
| Property value maximum / Eigenschaftswert-Maximum | not there | 400 of 300, 133 %, **Fail / Nicht erfüllt** |
| Property value conformance / Eigenschaftswert-Konformität | Info / Hinweis | not there |
| Product selection / Produktauswahl | one product fits | Info / Hinweis: no product fits, because the condition asks for 50 |

- The failing row offers 300. The selection row offers 400 for its condition. Both buttons must work.
- 3D view: nothing changes; the width of the body is its own entry.

## 5. English and German

- Switching the language changes texts only. German uses a decimal comma: 0,003 m³; −0,100 m.
- In German, "Produkt umbenennen" changes the German name, in English "Rename product" the English one.
- No `siFactor`, `dimSum`, `function_id`, `propertyId` or `metric` in a row. Quoted entries such as 'prop-dn' and 'decimal' are shown as entered, on purpose.

## 6. Vertices and memory

| Document | Drawn parts | Vertices |
|---|---|---|
| Demo | 3 (body, installation space, port) | **24** |
| Largest document of the range table | 126 | 9,200 |
| 60 objects that repeat 90 spheres through references | 126 | 175,944 |
| Upper bound for bodies | – | **480,000** (20,000 body primitives × 24) |

- A box, space, port or surface has 8 vertices, a cylinder 32, a sphere 84.
- Above 100,000 vertices round bodies are drawn with fewer sides (cylinder 16, sphere 24 vertices). The description of the 3D view then says "Round bodies are drawn with fewer sides, because the drawing is very large." / "Runde Körper sind mit weniger Seiten gezeichnet, weil die Zeichnung sehr groß ist." The examples must not show it. Before, a small document with repeated references could reach about 1.7 million vertices.
- What is not drawn beyond 20,000 body primitives is named in the same description.
- One set of vertices and triangles at the upper bound takes about 20 MB (calculated, not measured; the program holds more than one copy). The use of the whole program in a tab was not measured.
- Further bounds: 500 body outlines per diagram, 200 listed primitives, scripts of 10,000 bytes with 1 million steps.
- **Still growing with the document:** rows, spaces, ports, surfaces and two diagrams per geometry object. This is linear in what was entered, not in a number.

## 7. State of the checks

- This list belongs to the state of 10:56. The web core on the page is built from it (`~/norm-frozen`).
- Tested: `scene` 11 passed, 0 failed, 1 ignored. It contains the three edits and the vertex bound.
- **Not tested yet:** `inferences`, `checks-common`, `handcrafted` and `mutations` with the changes of this morning. That covers the two buttons in section 4, the German rename, the failing negative width and the new law "every remedy button helps its check", which may still find buttons without effect.
- Known: in the example `broken`, buttons for compositions and dictionary relationships cannot work, because the editor has no edit for these lists.

## 8. Downloads

Read from the sources; no download was started.

| Download | Where | `demo` | `ifc-box` ("IFC box" / "IFC-Quader") |
|---|---|---|---|
| "Download IFC catalogue" / "IFC-Katalog herunterladen" → `catalogue.ifc` | Catalogue mode, below the class tree | button | button |
| "Download IFC geometry" / "IFC-Geometrie herunterladen" → `geometry.ifc` | Product mode, below the geometry | **no button**, a line names the condition | button |
| "Download STEP geometry" / "STEP-Geometrie herunterladen" → `geometry.step` | Product mode, below the geometry | **no button**, a line names the condition | button |

- `demo` and `broken` have no geometry buttons, because the width of their body is bound to a property (`prop-dn`, from the next build `prop-width`). This is intended.
- IFC geometry also works for one cylinder or one sphere, STEP for one box only.
