# DIN V 18599 in the browser: what to check (24 December)

Written from the sources and the independent Python oracle. No page was opened and nothing was built.

**Where the numbers come from.** H′T, Q_P with its limit, Q_h,b and Q_c,b come from `🔮️oracles/⚖️compliance/🐍️.py`, which the green run test-small-5 compares with the Rust report. The numbers after an edit in the demo are the vectors `🌍️web-edits.tsv`, reproduced by the oracle and by the Rust test `the_edits_of_the_web_page_give_the_neutral_numbers`; edits of the compliant house come from the oracle only. Energy-flow figures were recalculated from the formulas in the source. Whole numbers may differ by 1 through rounding. There is no thousands separator.

## 1. Open the example

The site configuration names the example `demo`. A new document without an example is the "Compliant Detached House" instead. The two differ in energy carriers and photovoltaics, so first look at the heating carrier: natural gas is `demo`, wood is the other one.

| Shown | Demo | Compliant Detached House |
|---|---|---|
| Heating and hot water carrier | Natural gas / Erdgas | Wood / Holz |
| H′T and limit, W/(m²·K) | 0.239 and 0.342 (70 %) | the same |
| Q_P and limit, kWh/a | 11809 and 11360 (104 %) | 2687 and 11360 (24 %) |
| Q_h,b, kWh/a | 8537 (61.0 kWh/(m²·a)) | the same |
| Q_c,b, kWh/a | 621 | the same |
| Peak month | Dec / Dez, 1932 kWh | the same |
| Energy flow total: useful → final → primary, kWh/a | 10788 → 11036 → 12349 | 10788 → 11036 → 2687 |
| Photovoltaic credit in primary energy, kWh | 540 | 0, and no diagram "Monthly renewable electricity" |

- No row fails in either document. The report still does not comply, because rows are open: "Unverified basis" / "Ungeprüfte Grundlage". This is intended, also at 104 %.
- 3D view: one translucent zone box (11.83 × 11.83 × 2.60 m), nine envelope panels and the project site plate.
- Modes: Zones / Zonen, Balance / Bilanz, Systems / Anlagentechnik.

## 2. Change a U-value

Zones mode, select "North wall" / "Nordwand", properties window, field "U-value" / "U-Wert": 0.2 → **1.5**.

| Must change | Before | After |
|---|---|---|
| Row "Specific transmission heat loss H′T" / "Spezifischer Transmissionswärmeverlust H′T" | 0.239, Unverified basis / Ungeprüfte Grundlage | 0.355 against 0.342 (104 %), **Fail / Nicht erfüllt** |
| Q_h,b, kWh/a | 8537 | 13033 (93.1 kWh/(m²·a)) |
| Q_c,b, kWh/a | 621 | 358 |
| December bar, kWh | 1932 | 2708 |
| Q_P, kWh/a (limit stays 11360) | demo 11809, compliant 2687 | demo 17006 (150 %), compliant 3632 (32 %) |

- Pictures that must change: monthly balance bars, energy flow, and the diagram "U-value – North wall" / "U-Wert – Nordwand" (marker "Entered U = 1.50" / "Erfasster U-Wert = 1,50").
- 3D view: **the wall keeps its size and colour.** H′T belongs to the whole building, so the site plate and its label turn to the failing state. With the wall selected, its grip moves outwards (0.4 m per W/(m²·K)). An unchanged wall is not a fault.
- The failing row offers to lower the wall to the reference value 0.280 / 0,280.
- Do not test with 1.4: H′T is then 101 % but the row stays open, because the verdict depends on an unverified ground factor.
- Undo brings every number back.

## 3. Change the zone area

Zones mode, zone tree, field "Net floor area [m²]" / "Nettogrundfläche [m²]" of "Living" / "Wohnen": 140 → **150**.

| Must change | Before | After |
|---|---|---|
| Row "Net floor area vs zone areas" / "Nettogrundfläche gegenüber Zonenflächen" | Info / Hinweis | **Fail / Nicht erfüllt**: the zones (150.0 m²) are larger than the building (140.0 m²); the row compares these two areas, utilisation 107 % |
| Q_h,b, kWh/a | 8537 (61.0) | 8428 (56.2) |
| Q_P and limit, kWh/a | demo 11809 and 11360, compliant 2687 and 11360 | demo 11682 and 11267, compliant 2664 and 11267 |

- H′T must **not** change: the envelope areas are separate entries.
- 3D view: the zone box becomes wider and lower, 12.25 × 12.25 × 2.43 m, because the volume stays 364 m³. Walls, roof and floor follow.
- First line of the zone tree: "Building: 1 Zone, …" / "Gebäude: 1 Zone, …"; with two zones "2 Zones" / "2 Zonen".
- With 120 instead: the same row becomes Unverified basis / Ungeprüfte Grundlage, Q_h,b 8766 (73.1), Q_c,b 633, box 10.95 × 10.95 × 3.03 m.

## 4. Change the energy carrier

Systems mode, system chain, "Generation" / "Erzeugung", field "Energy carrier" / "Energieträger". This changes heating only; hot water has its own field.

| Heating carrier | f_P | Q_P demo | Q_P compliant |
|---|---|---|---|
| Natural gas / Erdgas | 1.10 / 1,10 | 11809 (104 %) | 10760 (95 %) |
| Wood / Holz | 0.20 / 0,20 | 3736 (33 %) | 2687 (24 %) |
| Electricity (grid mix) / Strom (Netzmix) | 1.80 / 1,80 | 16455 (145 %) | 17040 (150 %) |

- Must change: row "Primary energy screening" / "Vorprüfung der Primärenergie" (status stays open), the primary-energy side of the energy flow, and the factor list.
- With electricity the demo's photovoltaic credit rises from 540 to 2173 kWh.
- Must **not** change: H′T, Q_h,b, Q_c,b, final energy, monthly bars and the 3D geometry.

## 5. English and German

- Switching the language changes texts only; every number stays. German uses a decimal comma: 0,342; 61,0; 1,10.
- Look for leftovers: no `natural_gas`, `biomass` or `WFH` in either language. The one exception is the input-range row, which names schema fields on purpose.
- Reports after an edit in German: "Nicht erfüllt", "Ungeprüfte Grundlage", "Hinweis".

## 6. One final energy for heating

Systems mode: the system chain and the energy flow must both show **8970 kWh/a** final energy for heating (primary: demo 9867, compliant 1794). Until this morning the chain said 9646, because it left out the automation factor. It now has a row "Building automation class B" / "Gebäudeautomation, Klasse B": 8537 × 0.93 = 7940 kWh/a, and the last stage (transfer) hands over that amount.

## 7. Vertices and memory

| Document | Drawn parts | Vertices | Triangles |
|---|---|---|---|
| Demo, Compliant, Non-Compliant, Cooled office | 11 (1 zone, 9 components, site plate) | 264 | 132 |
| Two-zone house, the largest example | 12 | **288** | 144 |

- Every part is a box or a four-cornered plate: 24 vertices, 12 triangles. Labels, the selection frame and grips are not counted.
- **Memory of the largest example scene: below 50 kB** (estimate: about 13 kB of graphics buffers and up to 25 kB of scene data). The program itself needs far more; its use in a tab was not measured. The compiled Energy component alone was recorded at 132 MB before compression.
- Upper bound in the 3D view, from the shared limit on drawn parts: desktop 20,000 parts (480,000 vertices), tablet 8,000 (192,000), phone 3,000 (72,000).

**The memory rule:**

1. A U-value diagram draws at most 64 components: its own and the highest U-values. The title above the picture then says, for example, "(64 of 304 components shown)" / "(64 von 304 Bauteilen gezeigt)". The examples have at most four walls, so the note must not appear there.
2. There is still one diagram per component and one monthly balance per zone, so memory grows in step with the document, no longer with its square: about 6 MB for 1,000 walls (estimate).
3. The test `the_largest_shipped_building_has_288_vertices_and_a_component_adds_24` states the vertices.
