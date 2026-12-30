# VDI 3805 in the browser: what to check (24 December)

No page was opened. The numbers come from the Rust test `the_edits_of_the_web_page_give_the_listed_rows_and_the_oracle_agrees`: it makes exactly these edits, compares them with the list `🎬️scene/🧪️tests/🌍️web-page/🧫️fixtures/🌍️web-edits.tsv`, and the independent Python oracle confirms status and utilisation of the valve rows.

## 1. Open the example

The example is "Demo", a control valve DN 50 with its actuator. A new document has the same products.

| Shown | Value |
|---|---|
| Products | VLV-50-001 "Control valve DN50" / "Stellventil DN50", ACT-01 "Actuator" / "Stellantrieb" |
| kvs | 4.5 m³/h, German 4,5 |
| Row "Flow coefficient kvs in m³/h" / "Durchflusskoeffizient kvs in m³/h" | 4.500 of 2.500, 56 % |
| Failing rows | none |

- Many rows are open: "Unverified basis" / "Ungeprüfte Grundlage". No printed sheet has been read, so the limits are only those of the program. This is intended.
- 3D view (mode Product families / Produktfamilien): the valve 0.15 × 0.20 × 0.10 m, the actuator beside it, a translucent body "Geometry geom-valve-50" / "Geometrie geom-valve-50" 3 m behind the valve, and the ground plate.
- Modes: Sheets / Blätter, Product families / Produktfamilien, Performance / Kennlinien.
- The actuator carries the attributes of a valve (DN 50, kvs). The example stores it that way; it is no display fault.

Undo each edit before the next one.

## 2. Reverse the valve authority

Select the valve, window "Sheet attributes" / "Blattmerkmale", field "Authority min." / "Ventilautorität min.": 0.3 → **0.8** (the maximum stays 0.7).

| Row | Before | After |
|---|---|---|
| Valve authority range / Ventilautoritätsbereich | [0.3, 0.7], Pass / Erfüllt | [0.8, 0.7], **Fail / Nicht erfüllt** |

- This is the only row that changes.
- 3D view: the valve turns to the failing state. Its size and place stay; the actuator and the translucent body do not change.
- The remedy puts the two limits in order: minimum 0.7, maximum 0.8.

## 3. Choose a larger kvs

Same window, field "kvs [m³/s] = 4.5 m³/h": 0.00125 → **0.00175**, which is 6.3 m³/h. The label then says "= 6.3 m³/h".

| Row | Before | After |
|---|---|---|
| Flow coefficient kvs in m³/h / Durchflusskoeffizient kvs in m³/h | 4.500 of 2.500, 56 % | **6.300** of 2.500, 40 % |
| kvs curve endpoint in m³/h / kvs-Kennlinienendpunkt in m³/h | 4.500 of 4.275, 95 % | 4.500 of **5.985**, **133 %** |
| Curve point envelope / Kennlinienpunkt-Hüllkurve, point 2 | 4.500 of 4.725, 95 % | 4.500 of 6.615, 68 % |

- All these rows stay "Unverified basis" / "Ungeprüfte Grundlage", also at 133 %: the permitted difference between curve and kvs has no confirmed source.
- Performance mode: the pressure drop curve now ends at 7.56 m³/h (before 5.40). The stored curve still ends at 4.5; that is what the 133 % reports.
- 3D view: **no body, place or colour changes**, only the detail text of the valve.

## 4. Widen the body

Select "Geometry geom-valve-50", properties window, "Bounding box maximum X" / "Größtes X des Begrenzungsrahmens": 0.15 → **0.30** m. Dragging the width grip of the valve does the same.

- 3D view: the valve and its translucent body both grow to 0.30 m, and the actuator moves from 0.55 to 0.70 m along the row, so the gap of 0.40 m stays.
- No status changes. Two passing rows show a new number: "Geometry bounding box" / "Geometrie-Begrenzungsrahmen" 0.003 → 0.006 m³, and "Connection position" / "Anschlussposition" with the limit 0.15 → 0.30 m.

## 5. English and German

- Switching the language changes texts only. German uses the decimal comma: 4,5; 0,15.
- Coded entries read as names: "Flanged" / "Flansch", "PN 16", "Natural gas" / "Erdgas". Look for leftovers such as `flange`, `PN16` or `gas` outside the section "Source record fields" / "Quelldatensatzfelder", which shows the stored records on purpose.
- Pressure class, connection type, fuel and type code are chosen from a list: "Choose: …" / "Auswählen: …". The current one carries ● and "selected" / "gewählt".

## 6. Vertices and memory

| Document | Vertices |
|---|---|
| Demo and new document (3 bodies, ground plate) | 96 |
| Largest shipped dataset | 186 |
| Largest possible drawing (500 products, 500 geometries) | **77,000** |

What grows with an input, and where it stops:

| Input | Bound in the drawing |
|---|---|
| Products, geometries | the first 500 of each, said in the legend |
| Connections of a geometry | the first 50 are labelled, said in its text |
| Points of a curve | the first 500, said in the title |
| Product diagrams | the first 100, said in the title |
| Size of a body | drawn between 0.02 and 5 m |

- The largest drawing has 26,500 labels and dimensions. Its scene is 7 MiB as text and its diagrams 17 MiB, far below the limit of 256 MiB. The memory of the program itself in a tab was not measured.
- The test `every_shipped_and_extreme_document_stays_below_the_drawing_budget` states these numbers.
- Beyond 2,000 products, 20,000 records or 50,000 curve points no check runs, and one open row names the field.

## 7. No negative utilisation

The test `no_extreme_entry_gives_a_negative_or_endless_utilisation` sets every number of every sheet dataset to eight extreme values, from −1e300 to 1e300. One fault was found by reading and fixed: a slightly negative kvs beside a curve that hardly rises above 0 gave a negative utilisation in "kvs curve endpoint" and counted as met. It now fails.

## 8. Two places to look at first

Two editor tests were red on 24 December, 11:13. By reading, both tests were wrong, not the program (see the report); please still look at these on the page:

- **Product families mode, "Variant matrix" / "Variantenmatrix":** the row of VLV-50-001 must end with "? Unverified basis" / "? Ungeprüfte Grundlage" after a moment. A lasting "–" is a fault.
- **"Sheet attributes" / "Blattmerkmale":** the window must open completely, with the two "Choose" / "Auswählen" lists. Under "Add extension field by name" / "Erweiterungsfeld nach Namen hinzufügen", enter a name at "Catalogue" / "Katalog"; the field must appear under "Extension fields" / "Erweiterungsfelder" when you scroll there.

## 9. Select any sheet (next version, not in the delivered site)

The editor line that keeps the selection (`vdi3805-sheet-selection-editor.patch`) is in live since 24 December, 18:09; it must also be in the state the site is built from.

- **Click "Sheet 4 · Centrifugal pumps" / "Blatt 4 · Kreiselpumpen"** (mode Sheets / Blätter): the row is marked and the summary says "Selected sheet: Sheet 4 · Centrifugal pumps." / "Gewähltes Blatt: Blatt 4 · Kreiselpumpen."
- "Sheet attributes" / "Blattmerkmale" shows status, domain and edition of sheet 4, "Sheet 4 · Centrifugal pumps has no products yet." / "Blatt 4 · Kreiselpumpen hat noch keine Produkte.", the action "Add a product: Sheet 4 · Centrifugal pumps" / "Produkt hinzufügen: Blatt 4 · Kreiselpumpen" and the six attributes of a pump.
- **Use the action:** the new product belongs to sheet 4, and the window shows it at once. Its entries are 0 or empty, so its checks are open or failed.
- **Sheet 15** (reserved) and **Part 1** can be selected too, but offer no action and say why.
- The checks window shows all checks while an empty sheet is selected.
