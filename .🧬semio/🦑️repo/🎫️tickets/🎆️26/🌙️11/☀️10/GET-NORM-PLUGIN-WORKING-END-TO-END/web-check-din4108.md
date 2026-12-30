# DIN 4108 in the browser: what to check (24 December)

Written from the sources and the tests. No page was opened.

**Where the numbers come from.** The four edits are the vectors `🎬️scene/🧪️tests/🧫️fixtures/🌍️web-edits/🔣️.json`. The Rust test `the_edits_of_the_web_page_change_exactly_the_listed_rows_and_parts` makes exactly these edits and also requires that no other row changes. The independent calculation `🎬️scene/🔮️oracles/🌍️web-edits/🐍️.py` (exact fractions, convex hull for the condensate) confirms all 48 numbers.

## 1. Open the example

The site should open the example `demo`: "Compliant ETICS dwelling" / "Regelgerechtes WDVS-Wohnhaus". A new document without an example has the same content.

| Shown | Value |
|---|---|
| Elements | wall-north, roof, floor-ground |
| Zones | zone-living (80 m², 2 windows), zone-utility (12 m², 1 window) |
| Thermal bridges | tb-window-reveal (24 m), tb-eaves (20 m) |
| U-values wall, roof, floor, W/(m²·K) | 0.222, 0.167, 0.317 |

- **No row fails, and no row is met either.** The rows are open, "Unverified basis" / "Ungeprüfte Grundlage", because the printed standard has not been compared yet. The report therefore does not comply although the example is called compliant. This is intended.
- 3D view: three upright panels that show their layers, two flat zone plates behind them, two thermal bridges as bars in front, each in its own row and as long as entered.
- Modes: Component build-up / Bauteilaufbau, Moisture protection / Feuchteschutz, Summer heat protection / Sommerlicher Wärmeschutz, Thermal bridges / Wärmebrücken.

## 2. Make the wall insulation thin

Mode Component build-up, element wall-north, layer 3 "EPS insulation" / "EPS-Dämmstoff", field "Thickness" / "Dicke": 0.14 m → **0.02 m**.

| Row | Before | After |
|---|---|---|
| Minimum thermal resistance (Table 3) / Mindestwärmedurchlasswiderstand (Tabelle 3), at least 1.20 m²·K/W | 4.329, open | 0.901, **Fail / Nicht erfüllt** |
| Mould criterion f_Rsi / Schimmelpilzkriterium f_Rsi, at least 0.70 | 0.946, open | 0.790, open |
| Element U′ with thermal bridges / Bauteil-U′ mit Wärmebrücken, comparison value 0.730 | 0.238, open | 0.950, open |
| Zone transmission heat loss H_T in W/K / Transmissionswärmeverlust der Zone H_T in W/K, comparison value 88.899 | 22.267, open | 50.739, open |
| Areal mass m′ / Flächenbezogene Masse m′, kg/m² | 468.6 | 466.2 |

- The window line changes from U = 0.222 to **U = 0.934 W/(m²·K)**, and the failing check offers a larger thickness.
- 3D view **must change**: the panel wall-north becomes thinner (403 → 283 mm) and turns to the failing colour with hatching. **Must not change**: every other part.
- U′ stays open although it is exceeded: it is a derived comparison without a known clause.

## 3. Enlarge the south window

Mode Summer heat protection, zone-living, window win-south, field "Area" / "Fläche": 8 m² → **30 m²**.

| Row | Before | After |
|---|---|---|
| Summer heat protection S_vorh / Sommerlicher Wärmeschutz S_vorh | 0.0425, at most 0.125, open | 0.111, at most 0.062, **Fail / Nicht erfüllt** |

- 3D view **must change**: the plate of zone-living turns to the failing colour. **Must not change**: its size, because it shows the floor area; windows are not drawn as parts.
- With 20 m² the value is 0.078 and the row stays open.

## 4. Take the vapour barrier out of the roof

Mode Moisture protection, select roof, layer 2 "PE vapour barrier" / "PE-Dampfbremse", field "Water vapour resistance factor μ" / "Wasserdampf-Diffusionswiderstandszahl μ": 500000 → **10**.

| Row | Before | After |
|---|---|---|
| Annex A condensation screening / Tauwasser-Vorprüfung nach Anhang A, at most 1.0 kg/m² without condensate, 0.5 at mineral wool | 0.000, open | 3.229, open |
| Annex A drying capacity / Verdunstungspotenzial nach Anhang A | does not apply / nicht anwendbar | 3.229 against 2.221 kg/m², open |

- The Glaser diagram **must** show one condensation plane where there was none, and the vapour pressure touches the saturation pressure there.
- Both rows stay open although the values are exceeded, because site and roof exposure are not entered. This is intended.
- 3D view: **no visible change.**
- The drawings always use the fixed winter climate of Annex A (20 °C and 50 % inside, −5 °C and 80 % outside). The indoor climate entered in the same window decides only the mould check: with 60 % humidity its minimum rises from 0.70 to 0.82.

## 5. Make the eaves worse

Mode Thermal bridges, tb-eaves, field "Linear thermal transmittance ψ" / "Längenbezogener Wärmedurchgangskoeffizient ψ": 0.1 → **0.5**.

| Row | Before | After |
|---|---|---|
| Calculated thermal-bridge surcharge / Berechneter Wärmebrückenzuschlag ΔU_WB, at most 0.050 | 0.016, open | 0.056, **Fail / Nicht erfüllt** |
| U′ of wall-north, roof, floor-ground | 0.238, 0.183, 0.333 | 0.278, 0.223, 0.373, all open |

- 3D view: no part changes shape and none gets the failing hatch. The surcharge belongs to the whole building, so only the project plate and its label carry it, with a utilisation of 1.12 instead of 0.32.

## 6. English and German

- Switching the language changes texts only. German uses a decimal comma: 0,934; 0,110.
- No stored names such as `gypsum_plaster` or `exterior` in the windows, the catalogue or the pickers. Names a user gives, such as `wall-north`, stay as entered.
- Known remainder, in shared code: open rows list the identifiers of the unconfirmed values, for example `ndp.din4108-4.lambda.eps`.

## 7. What was wrong and is fixed

| What a visitor saw | Now |
|---|---|
| Layer window: "limit 0.000" at every ordinary wall, and no failure or remedy when it was too thin | It follows Table 3 (R against the minimum); a failed minimum is never hidden behind an open U-value |
| Moisture window: "at indoor climate" of the entry, but the drawings never followed it | The fixed climate is named, and the mould check that does follow the entry is listed there |
| 3D: every thermal bridge cut to 10 m; the grip of a 24 m bridge set 10 m or less | True length up to 30 m, beyond that the description says so; no grip where it would stand at another value |
| Two U-values for one element as soon as a correction ΔU was entered | One U-value, with the correction, everywhere |
| Roof 374 mm in 3D, 373 mm in the window; vapour barrier "0 mm" | 373 mm in both; 0.2 mm |
| "-0.000 kg/m²"; H_T in W/(m²K), condensate in kg, ψ in W/(m²K) | 0.000 kg/m²; W/K, kg/m², W/(m·K) |
| Stored names in the catalogue; the material as free text with its stored name | Names in both languages; the material is a picker |
| Airtightness under "Surcharge ΔU_WB", ventilation under "Indoor climate", both without any effect there | One group that says they are only recorded and where they are assessed |

## 8. Vertices and what grows with an input

| Document | Drawn parts | Vertices |
|---|---|---|
| Demo, the largest example | 16 boxes: 11 layers, 2 zones, 2 bridges, site plate | **384** |
| Failing example "thin insulation" | 13 boxes | 312 |

- Every box has 24 vertices. Areas, lengths and floor areas up to the largest number add none.
- **Layers:** up to 16 per element are drawn one by one; beyond that the first 15 and one block "n further layers" / "n weitere Schichten" with the right total thickness. Temperature, Glaser and layer drawings stop at 16 layers, and a sentence says so.
- **U-value bars:** at most 64, the followed element and the highest values; the title says how many are shown.
- **Grows in step with the document:** one panel per element, one plate per zone, one bar per bridge, and up to two profiles per element in the diagrams window. The memory in a browser tab was not measured.

**After the site was built (24 December, night):** the summer row and the condensate limit of the roof edit (0.5 instead of 1.0 kg/m²) changed with the unsafe-side fixes. The delivered site still shows the old numbers: S 0.041 and 0.110 against 0.100, condensate limit 1.0, condensate 3.211 against 2.209. After `registry-din4108.patch` the permissible solar entries are 0.138 and 0.075 instead of 0.125 and 0.062.
