# EN 1991 in the browser: what to check (24 December)

No page was opened. The numbers come from a Rust test run on 24 December at 10:31 that made exactly these edits in the example the page opens. The test `the_edits_of_the_web_page_give_these_numbers` (scene crate, `🧪️tests/🌍️web-page`) now repeats them; its first result is recorded in section 9.

## 1. Open the example

The page opens `de-office-compliant` ("DE Office Compliant" / "DE Büro konform"): an office of 25 x 15 x 20 m with a duopitch roof, a crane runway and a silo. It is not the new document, which is the bridge showcase.

| Shown | Value |
|---|---|
| Floor `office-l1` | 240 m², category B1, required q_k 1.083 of 2.5 kN/m² (43 %) |
| Snow on `roof-main` | s_k 0.85, required 0.680 of 1.000 kN/m² (68 %) |
| Wind on `facade-d` | required 0.828 of 1.200 kN/m² (69 %) |
| Slab `slab-rc` | 0.20 m reinforced concrete, required 5.00 of 6.00 kN/m² (83 %) |
| Crane wheel load | 127.0 of 150.0 kN (85 %) |
| Silo, horizontal pressure | 25.4 of 60.0 kN/m² (42 %) |
| Largest utilisation | 100 %, the partition allowance: 0.80 of 0.80 kN/m² |
| Failing rows | none of 31 |

- Most rows are open: "Unverified basis" / "Ungeprüfte Grundlage". Their table values have no confirmed source yet. This is intended.
- Modes: Imposed loads / Nutzlasten, Snow / Schnee, Wind / Wind, Thermal and accidental / Temperatur und außergewöhnlich.
- In "Thermal and accidental" the lists of thermal sections and impacts are empty: the office has none. The add rows work.

## 2. Change the use of the floor

Imposed loads mode, floor `office-l1`, category **B1 → C3** (the window steps through the table; the properties window offers the list).

| Row | Before | After |
|---|---|---|
| Imposed characteristic floor load q_k / Charakteristische Deckennutzlast q_k | 1.083 of 2.5 kN/m² | **3.708** of 2.5 kN/m², 148 %, **Fail / Nicht erfüllt** |
| Total imposed force q_k·A / Gesamte Nutzlastkraft q_k·A | 260 of 600 kN | **890** of 600 kN, **Fail / Nicht erfüllt** |
| Concentrated imposed load Q_k / Charakteristische Einzellast Q_k | 1.0 of 20 kN | 4.0 of 20 kN, stays open |

- 3D view: only the floor and its load change; the label reads "Category C3" / "Kategorie C3" and shows the failing state.
- Snow, wind, crane and silo must **not** change.

## 3. Move the building up the mountain

Snow mode, field "Altitude above sea level [m]" / "Geländehöhe über NN [m]": 150 → **600**. Undo edit 2 first.

| Shown | Before | After |
|---|---|---|
| Ground snow load s_k | 0.85 kN/m² | **2.06** kN/m² |
| Row "Snow load on roof" / "Schneelast auf dem Dach" | 0.680 of 1.000 kN/m² | **1.649** of 1.000 kN/m², 165 %, **Fail / Nicht erfüllt** |

- 3D view: the snow on both roof slopes grows and shows the failing state; labels "μ₁ = 0.80, s = 1.65 kN/m²" / "μ₁ = 0,80, s = 1,65 kN/m²". Building, wind zones and floor keep their size and colour.
- The wind row must **not** change (0.828 kN/m²). The site label shows 600 m, and the open row on the air temperatures takes the altitude into account.

## 4. Thicken the slab

Select the slab `slab-rc` in the outliner, properties window, thickness: 0.2 → **0.3** m. Undo edit 3 first.

| Row | Before | After |
|---|---|---|
| Permanent self-weight g_k / Charakteristisches Eigengewicht g_k | 5.00 of 6.00 kN/m² | **7.50** of 6.00 kN/m², 125 %, **Fail / Nicht erfüllt** |

- 3D view: only the slab and its load change. No other row changes.

## 5. English and German

- Switching the language changes texts only. German uses a decimal comma: 1,083; 0,85.
- Ids that a user enters (`office-l1`, `roof-main`, `slab-rc`) stand in both languages on purpose.
- "1 Dokument-Prüfungen" beside the building is the shared text and must read "1 Dokument-Prüfung".

## 6. One number for one thing

Found by reading the windows, corrected on 24 December. If the page shows an old number, it was built from an older state.

| Place | Old | Now, as in the row |
|---|---|---|
| Floor in the 3D view, q_k | 0.97 kN/m² (reduced once more for the storeys, which is for columns) | 1.083 kN/m² |
| Silo in the 3D view and diagram, p_h at the bottom | 21.66 kN/m² (mean material values) | 25.4 kN/m² |
| Silo, wall friction p_w | 8.66 kN/m² | 8.5 kN/m² |
| Silo, patch load | 4.33 kN/m² | 5.1 kN/m² |
| Wind window, w_e of `facade-d` | q_p at z = 8 m | q_p at the reference height z_e = 15 m, 0.772 kN/m² |

- The vertical silo pressure in the diagram has no row. It uses mean values and now says so: "(mean values)" / "(Mittelwerte)".
- The label of the design case shows internal names: "case-e11-04 E11.04 - Area A 30 m²" / "… Fläche A 30 m²". The text is shared (`🗂️design-case/🧊️forms`); it should use the title "Imposed-load reduction of the office floors" / "Nutzlastabminderung der Bürogeschosse".

## 7. Negative utilisation

Every number of four documents (showcase, office, all design cases, parametric fire) was set to 7 extreme values: 6,413 evaluations, 12 negative utilisations.

- One was unsafe: design check E17.07 with a negative input **passed** with -175,000,000. The other 11 were open rows with a negative number.
- Now a negative demand or limit leaves the row open, without a utilisation, and says why. The test `no_extreme_number_makes_a_utilisation_negative_or_endless` repeats the evaluations.

## 8. Vertices and memory

Counted at the finest level of detail.

| Document | Drawn parts | Vertices | Scene data |
|---|---|---|---|
| Office (the page opens it) | 93 | 226,692 | 149 kB |
| New document = bridge showcase | 321 | 505,135 | 444 kB |
| Largest stored test example (carriageway beyond the model) | 383 | 613,175 | 527 kB |
| Showcase with every length 10 km or 1,000,000 km | 323 | 502,651 | 467 kB |

- A large **number** adds no vertices: carriageways are drawn with at most 32 lanes, curves with fixed point counts. The test `the_scene_stays_within_its_vertices_whatever_length_is_entered` states the bounds.
- The scene grows in step with the **number of rows**, and there is no upper bound yet. A roof is the most expensive row:

| Rows in the list | Vertices | Scene data |
|---|---|---|
| 100 / 400 roofs | 2.4 / 8.9 million | 1.6 / 6.0 MB |
| 100 / 400 wind faces | 1.0 / 3.3 million | 0.7 / 2.6 MB |
| 100 / 400 floors | 0.6 / 1.6 million | 0.4 / 1.1 MB |
| 100 / 400 bridge lanes (showcase) | 1.3 / 3.5 million | 3.2 / 11.9 MB |

- Estimate at 32 bytes per vertex, without indices: office 7 MB, showcase 16 MB, 100 roofs 76 MB, 400 roofs 285 MB. So 400 roofs would break the aim of 256 MiB. No example comes near this; a visitor would have to add the roofs one by one.
- The memory of the program in a tab was not measured.

## 9. First test result
Site run of 24 Dec, 12:58 (`🗑️generated/en1991-site-small.txt`), state of 10:56: scene crate 86 passed, 1 failed, 1 ignored. The four tests of `web_page` passed. Red as intended: `golden_scene_matches_committed_bytes`.

The numbers above belong to that state. The review of the same evening changed load values; see `unsafe-review-en1991.md`. The three edits of this page use none of the changed values; the Rust tests have not run on the new state yet.
