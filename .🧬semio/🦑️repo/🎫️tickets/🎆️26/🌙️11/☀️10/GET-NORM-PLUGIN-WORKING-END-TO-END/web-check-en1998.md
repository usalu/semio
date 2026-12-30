# EN 1998 in the browser: what to check (24 December)

Written from the sources, a Rust probe of 10:29 and an independent Python calculation. No page was opened.

**Where the numbers come from.** A Rust probe opened the example, made exactly these edits and printed every changed row. `🔮️oracles/🌍️web-edits/🐍️.py` calculates the same rows independently, and both agree in all printed digits. The permanent Rust test `the_edits_of_the_web_page_give_the_listed_numbers_and_move_only_what_they_change` has not run yet.

## 1. Open the example

The site opens `seismic-rc-frame`: "Seismic RC frame (DE S_aP,R 1.5 m/s², compliant)" / "Erdbeben-Stahlbetonrahmen (DE S_aP,R 1,5 m/s², konform)".

| Shown | Value |
|---|---|
| Building | Office RC frame, 24 × 16 m, 4 storeys of 3.5 m, two frames sys-x and sys-y |
| Fundamental period T1 | 0.54 s |
| Base shear F_b in x and in y | 155 kN of 1,200 kN, 0.13 |
| Storey shear s1 to s4 | 0.60, 0.52, 0.40, 0.22 |
| P-Δ sensitivity s1 to s4 | 0.78, 0.72, 0.68, 0.64 |
| Interstorey drift s1 to s4 | 0.15, 0.17, 0.19, 0.21 |

- **No row fails, but the report does not comply.** The rows are open, "Unverified basis" / "Ungeprüfte Grundlage", because their values have not been compared with the printed standard. This is intended, although the example is called compliant.
- 3D view, 156 parts: four storey plates, 80 columns, three joints, storey masses, force arrows, drift bars, a shear block beside the building and the spectrum surface.
- Windows: "Model" / "Modell" and "Diagrams" / "Diagramme".
- The plan of the building tells 1.00. That is the behaviour factor q at its limit q_max, not a load-bearing reserve of zero.

## 2. Double the ground motion

Site, field "DE plateau spectral acceleration S_aP,R (subsoil A-R, 475 a)" / "DE-Plateau-Spektralbeschleunigung S_aP,R (Untergrund A-R, 475 a)": 1.5 → **3.0**.

| Row | Before | After |
|---|---|---|
| "Seismic base shear F_b ≤ V_Rd" / "Erdbeben-Querkraft F_b ≤ V_Rd", x and y | 0.129 (155 kN) | 0.258 (310 kN) |
| "Storey shear V_i ≤ V_Rd,i" / "Geschossquerkraft V_i ≤ V_Rd,i", s1, x and y | 0.597 | 1.007, **Fail / Nicht erfüllt** |
| the same, s2 | 0.524 | 0.897 |
| "P-Δ sensitivity θ" / "P-Δ-Empfindlichkeit θ", s1 | 0.781 | 0.391 |

- P-Δ goes **down**. This is not a fault: the drift is an entered value and stays, while the storey shear in the denominator doubles. For the same reason the storey shear grows by less than two.
- A new row appears for the site, "DE a_gR derived from plateau acceleration S_aP,R" / "DE a_gR aus Plateau-Beschleunigung S_aP,R", as a warning, because the separately stored a_gR (0.6 m/s²) no longer fits. With it a small project site plate appears in the 3D view. This is intended.
- 3D view: the arrows grow (s4 from 76 to 151 kN), the spectrum surface rises, the plate of s1, its columns and its shear block turn to the failing state.
- Must not change: T1 (0.54 s), the drift rows, the size of the building.

## 3. Raise the ground storey

Storey s1, field "Storey height" / "Geschosshöhe": 3.5 → **5.0**.

| Row | Before | After |
|---|---|---|
| T1 | 0.54 s | 0.59 s |
| Base shear, x and y | 0.129 (155 kN) | 0.120 (144 kN) |
| Storey shear, s1 | 0.597 | 0.529 |
| P-Δ, s1 | 0.781 | 0.590 |
| P-Δ, s2 | 0.722 | 0.800 |
| Interstorey drift, s1 | 0.152 | 0.107 |

- No row may fail.
- 3D view: the columns of s1 become longer and everything above moves up by 1.5 m. The plan stays 24 × 16 m.

## 4. Weaken one direction

System sys-x, field "Base shear resistance VRd" / "Querkrafttragfähigkeit VRd": 1,200 kN → **100 kN**.

| Row | Before | After |
|---|---|---|
| Base shear, x | 0.129 | 1.550, **Fail / Nicht erfüllt** |
| "Combined horizontal components E + 0.30·E⊥ ≤ V_Rd" / "Kombination der Horizontalkomponenten E + 0,30·E⊥ ≤ V_Rd", x | 0.168 | 2.015, **Fail / Nicht erfüllt** |
| Base shear, y | 0.129 | 0.129 |

- Only these two rows may fail. In the 3D view only the marker on the spectrum surface turns to the failing state. Storey shear, P-Δ, drift and the size of every part stay.
- The failing row offers a larger resistance as the remedy.
- Undo brings every number back.

## 5. English and German

- Switching the language changes texts only. German has a decimal comma: 0,78; 3,50 m.
- No internal names such as `Kl2` or `SteelDeck` in either language.

## 6. Two numbers that look like a contradiction

- **Storey shear:** the text of the shear block gives V_i = 201 kN, the resistance is 400 kN, and the utilisation is 0.60, not 0.50. The check multiplies V_i by the second-order factor 1/(1 − θ) = 1.19; the text gives V_i without it.
- **Plan of the building:** until this morning the text said 0.66 while the colour stood for 1.00. Corrected; both are now 1.00.
- **Worst utilisation of the scene:** until this morning the description said 100000000 %. It came from the wall ratio of simple masonry buildings, which was also evaluated for this concrete frame. That row is now "Not applicable" and the description must say 100 % (q at its limit).

## 7. Vertices and memory

| Document | Drawn parts | Vertices | Scene data | Diagram data |
|---|---|---|---|---|
| The example that opens | 156 | 9,223 | 0.25 MB | 0.10 MB |
| Office without entered joints | 233 | 11,071 | 0.34 MB | 0.10 MB |
| Largest shipped document, full showcase | 887 | **86,013** | 1.42 MB | 0.43 MB |

- Counted in Rust at the finest level of detail; data sizes are those of the JSON text.
- **What grows with an input:** the number of storeys and of rows. Columns are bounded: 2 to 6 per direction, so at most 36 per storey, whatever the plan size. A soil profile has at most 400 depths. Buildings above 200 storeys and bridges above 200 supports are reported as open and not calculated; whether such a building is also left out of the drawing has not been tested.
- The vertices of extreme documents and the memory of the program in a tab were not measured.

## 8. Negative utilisation

A search changed every kind of number in the full showcase and in the multi-part example, one at a time, to zero, a thousandth, 30 times, 1,000 times and, where allowed, ten times with the opposite sign: 1,696 evaluations. One row went negative: the normalised axial force of a column in tension, -3.6. It was open, not met. It now shows 0. No other utilisation was negative or not finite.
