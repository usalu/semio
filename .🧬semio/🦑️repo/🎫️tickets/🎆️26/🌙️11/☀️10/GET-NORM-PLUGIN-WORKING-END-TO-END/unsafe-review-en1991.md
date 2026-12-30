# 🔎️ EN 1991: review for results on the unsafe side (24 Dec 2026)

Follows `unsafe-pattern-review-2026-12-24.md`. State: fixed in live, **not compiled and not run in Rust** (no build slot). Checked so far: the Python oracles, the committed rows against them and hand calculations; every changed Rust file parses.

No row was a plain green pass because of these faults: all 703 EN 1991 registry values are unverified, so such a row reads "covered, basis open". It still accepted a load that was too small.

## Sources read
- P1: DIN EN 1991-1-1 with NA and DIN EN 1991-1-2, Nds. MBl. 37a/2012, Anlagenband 1 (official reprint, already cited in the registry)
- P2: EN 1991-1-4:2005+A1:2010, P3: EN 1991-1-3:2003, P4: EN 1991-1-5:2003, P5: EN 1991-3:2006, P6: EN 1991-4:2006 (copies found on the web, text layer; the editions still have to be recorded by whoever verifies the rows)
- P7: DIN EN 1991-1-3 and DIN EN 1991-1-4 with their German annexes, 2010-12, Nds. MBl. 37b/2012, Anlagenband 2 (official reprint)
- P8: EN 1991-2:2003, P9: EN 1991-1-6:2005, P10: EN 1991-1-7:2006 (web copies, like P2 to P6)
- D: Dlubal knowledge base 001554 and 001611 (secondary source for the German wind and snow annexes)

No registry value was marked verified.

## Fixed (Rust, oracle, committed case)
| No. | Pattern | Input | Before | After | Source |
|---|---|---|---|---|---|
| 1 | wrong table value | German Q_k: B1; B2; C4 and D3 | 1.0; 1.5; 4.0 kN | 2.0; 3.0; 7.0 kN | P1 Table 6.1DE |
| 2 | wrong table value | German stairs T1; T2 | 2.0; 3.0 kN/m² | 3.0; 5.0 kN/m² | P1 Table 6.1DE |
| 3 | 5 | German category F, A ≤ 20 m² | 2.5 kN/m² | 3.5 kN/m² | P1 Table 6.8DE |
| 4 | wrong table value | EN C3 q_k; C4 Q_k | 4.0 kN/m²; 4.0 kN | 5.0; 7.0 | P1 Table 6.2 (underlined values) |
| 5 | wrong table value | German barrier: B2, B3, C1; C6 | 0.5; 1.0 kN/m | 1.0; 2.0 kN/m | P1 Table 6.12DE |
| 6 | 5 | German partition, wall 5.5 kN/m | 1.6 kN/m² | refused: line load of its own | P1 NCI 6.3.1.2 (8) |
| 7 | 7 | duopitch roof, wind at 90°, factor on q_p: G at 45°; F at 45°; H at 30° | 1.0; 1.0; 0.7 | 1.6; 1.3; 1.0 | P2 Table 7.4b |
| 8 | 1 | site II, IV upwind at 200 m, z = 10 m, v_b = 25 m/s | 0.505 kN/m² | 0.919 kN/m² | P2 A.2, procedure 1 |
| 9 | 1 | flat roof, h = 10 m, parapet 1 m | 0.665 kN/m² | 0.689 kN/m² | P2 7.2.3 (3) |
| 10 | 5 | German site at 1,000 m | 0.665 kN/m² | 0.798 kN/m²; above 1,100 m the row stays open | P7 NA.A.2, page 14 |
| 11 | 3 | snow sliding from an upper roof of 20°, 10 m | μ_s = 0.40 | 1.10 | P3 5.3.6 (1); the 0.8 for every pitch: D |
| 12 | 3 | 45° roof with snow guard, s_k = 0.85, b = 8 m | μ = 0.4, F_s = 1.92 kN/m | 0.8, 3.85 kN/m | P3 5.3.2 (2), 5.3.3 (2) |
| 13 | 7 | silo wall friction (γ 25, A/U 1 m, μ 0.4, K 0.5) at 2 m; 10 m | 7.96; 21.3 kN/m² (below the mean 8.24; 21.6) | 10.6; 23.4 kN/m² | P6 Table 3.1: upper μ **and upper K** |
| 14 | 1 | E4.04 discharge pressure (γ 16, A/U 1.5 m, 15 m) | 59.7 kN/m² | 69.5 kN/m² | P6 Table 3.1 |
| 15 | 3 | centrifugal force, 9 m carriageway, one lane entered, r = 150 m | 120 kN | 240 kN | all notional lanes are loaded |
| 16 | arithmetic | E17.08 plastic deformation (1,500 kg, 10 m/s, F_pl 100 kN, y_el 0.1 m) | 0.744 m | 0.800 m | energy balance |
| 17 | 8 | E12.03 both detectors and both brigades | δ_n = 0.302 | 0.445 | P1 Table E.2 |
| 18 | 6 | E12.03 without safe access routes | factor 1.0 | 1.5 | P1 E.1 (4) |
| 19 | wrong table value | E15.02, composite deck, 100 mm surfacing, heating | 10.5 K | 15.0 K | P4 Table 6.2 |
| 20 | wrong table value | thermal section, concrete deck, waterproofed, heating | 15.0 K | 22.5 K | P4 Table 6.2 |
| 21 | 8 | SW/2 with α = 0.75 | 112.5 kN/m | 150 kN/m | P8 6.3.2 (3) and Table 6.1, pages 68 and 69 |
| 22 | 2 | E12.10 imported fire curve, time after its last point | last temperature kept | refused | – |

Corrected on the way: forklift axle loads from P1 Table 6.6 (before: net weight plus hoist load, partly too strict); German D1 2.0/2.0 (before 5.0/4.0, too strict); the wind window took the EN wind velocity for German sites in terrain 0 and I; duopitch roofs flatter than 5° now use the flat roof table; E3.02 is named the mean wheel load.

**Why it stayed hidden:** the oracle held the same table values, skipped every document with a terrain change, and five committed rows pinned wrong numbers (B2 concentrated load, B2 barrier, E17.08, E12.03 without access routes, 6 kN/m partition).

New committed document `🚦️check-outcome/governing-site-fail` (rows `fail-site-01` to `-06`): the numbers were calculated by hand and agree with the oracle. 28 further rows in the catalogue feature, 8 Rust tests.

## Second round, after reading P7 to P10
All of these gave a load that was too small. New document `🚦️check-outcome/german-annex-fail`, rows `fail-german-01` to `-10`: all ten were accepted before and fail now.

| No. | Input | Before | After | Source |
|---|---|---|---|---|
| 23 | German wall zone A, h/d = 5, 1 m² | c_pe −1.4 | −1.7 (10 m²: −1.4 instead of −1.2) | P7 Table NA.1, page 8 |
| 24 | German wall zones C at h/d = 5 and E at h/d ≤ 0.25, 1 m² | −0.5; −0.3 | −0.7; −0.5 | P7 Table NA.1 |
| 25 | German flat roof zone I | −0.2 | −0.6 | P7 NCI to 7.2.3, page 8 |
| 26 | German c_prob for more than 50 years, p = 0.01 | 1.038 | 1.050 (K = 0.1, n = 1); below 50 years smaller than before | P7 NDP to 4.2 (2)P note 5, page 5 |
| 27 | German site III, category I upwind at 2 km; or a building above 50 m | site category | smoother category up to 3 km, above 50 m always | P7 NA.B.2 (2), page 17 |
| 28 | German category I, wind zone 4, up to about 4 m height | 1.06 kN/m² at 2 m | 1.10 kN/m² | P7 Eqs. NA.B.7 and NA.B.8, page 19 |
| 29 | German roof with entered C_e = 0.8, C_t = 0.9 | 72 % of the snow load | 100 %: both are 1.0 in Germany | P7 NDP to 5.2 (7) and (8), page 7 |
| 30 | German roof step without sliding snow | μ at most 2.0 | sum at most 2.4, at least 1.2 for s_k above 3 kN/m² | P7 Eqs. NA.4, NA.5, NA.7, page 10 |
| 31 | derailment, situation I, α = 1 | 45 kN/m | 112 kN/m; the text names the four axle loads that act in addition | P8 6.7.1 (3), page 113 |
| 32 | footbridge service vehicle | 40 kN axle | 80 kN, the heavier axle | P8 5.6.3 (2), page 64 |
| 33 | rail group, traction and braking, α = 1.33 | without α | with α | P8 6.5.3 (4), page 98 |
| 34 | rail group with SW/2 (gr16, 17, 26, 27) | LM71 loads only | at least 150 kN/m and 35 kN/m braking | P8 Tables 6.1 and 6.11, Eq. 6.22 |
| 35 | rail nosing force, α = 0.75 | 75 kN | 100 kN | P8 6.3.2 (3) |
| 36 | rail centrifugal factor f, long bridges above about 200 km/h | down to 0.2 and lower | at least 0.35, constant above 300 km/h | P8 6.5.1 (8), page 94 |

Less strict than before, because the print says so: wall zone E at h/d = 5 (−0.5 instead of −0.7 for 10 m²), and the German limit of 2.4 also holds with sliding snow. A rail group factor below Table 6.11 now adds a sentence to the row; the print allows it only for favourable effects.

**Numbers 10, 12 and 21 are now confirmed in print; number 11 in the EN text.** Only its factor 0.8 for upper roofs above 30° stays secondary.

### Site examples, old and new
- `de-office-compliant`: 0 failing rows, still 0. No verdict changes.
- `multi-fail-noncompliant`: 15 failing rows, still 15. No verdict changes.
- `bridge-showcase`: 36 failing rows, still 36. No verdict changes.

### Tables read in print
| Part | EN text | German annex |
|---|---|---|
| 1-1 | yes | yes |
| 1-2 | yes | yes |
| 1-3 | yes | yes |
| 1-4 | yes | yes |
| 1-5 | yes | **no** |
| 1-6 | yes | **no** |
| 1-7 | yes | **no** |
| 2 | yes | **no** |
| 3 | yes | **no** |
| 4 | yes | **no** |

"Yes" means the document is at hand. Compared value by value: 1-1 Tables 6.1 to 6.12; 1-2 Tables E.1, E.2, E.4; 1-3 Table 5.2, 5.3.6, 6.2 and German annex; 1-4 Tables 7.1, 7.2 (zone I), 7.4a, 7.4b, German NA.1 and Annexes NA.A and NA.B; 1-5 Table 6.2; 1-6 Tables 3.1 and 4.1; 1-7 Tables 4.1 and 4.4, 4.7, D.2; 2 Tables 4.2, 4.3, 6.1, 6.11 and 6.5, 6.7.1; 3 clause 2.10; 4 Table 3.1. Everything else in these parts is readable but not yet compared.

The German annexes were the 2010-12 editions. A search result names a 2019-04 edition of DIN EN 1991-1-3/NA; the 2021 volume that may hold it exceeds the download limit.

## Third round: remaining tables, value by value
**Three more places where a load that is too small was accepted. Fixed in live (Rust, oracle, cases).** They need `registry-en1991-2.patch`, applied together with the live code.

| No. | Input | Before | After | Source |
|---|---|---|---|---|
| 37 | silo pressures and wall friction, any solid | scatter a_K 1.2 and a_μ 1.15 for every solid | the largest of the named solids: 1.31 and 1.28 (for example +10 % pressure) | P6 Table E.1, page 99 |
| 38 | silo patch load | 0.2 · p_hf, filling only | discharge patch C_pe · C_h · p_hf with C_op = 1; for h_c/d_c = 2 this is 0.38 · p_hf | P6 Eqs. 5.27 to 5.32, page 47 |
| 39 | footbridge with a service vehicle | horizontal force 10 % of the crowd load | also 60 % of the vehicle, 72 kN | P8 5.4 (2), page 62 |

**Silo rows now have three results.** The stored solid is no input. A load too small even for the solid with the least scatter (1.07, 1.07, C_op 0.4) fails. A load that covers some solids but not all stays open and says so. A load that covers all of them is covered. Clean solution: an input for the stored solid; that changes the schema, so I did not do it before the build.

**Gas explosion:** the row now checks A_v/V against 0.05 to 0.15 1/m and takes at most 50 kN/m² (P10 D.2 (2) and (3), page 65). Outside the range it stays open, unless the part of the pressure that is certain already fails it. Four test documents had 0.02 1/m; their vent area is now 8 m² instead of 2 m².

### Compared, all equal
- 1-1: densities of concrete, steel (77.0; the top of the range is 78.5), aluminium, glass
- 1-2: Table E.4, German Table BB.1, Annex C heat flux (C.4 to C.6), limits of Annex A
- 1-4: Tables 4.1, 8.1 (both sides), F.2 for buildings, c_f,z ± 0.9, traffic heights 2 m and 4 m, German profiles and wind zones
- 1-5: Table 6.1; 1-6: Table 3.1; 1-7: forces on piers and decks (Tables 4.1 and 4.2, motorways), factors of 4.7 and Annex D
- 2: Table 4.2, load models 2 and 4, braking, collision forces, footbridge loads, rail loads
- 3: Tables 2.4, 2.5 and 2.6, friction factors; 4: Table 2.1, C_h and C_w, limits of slenderness

### Different, not changed
- **Densities, possibly too small:** hardwood 8.0 (up to 10.8), glued laminated timber 4.2 (up to 4.4), natural stone 27.0 (up to 31.0), mortar 21.0 (up to 23.0), asphalt 23.0 (mastic asphalt and asphalt concrete 24.0 to 25.0). They are the repository's own choices inside a range. A choice of the exact material would solve it.
- **Damping, possibly too large:** E14.15 offers 0.10 for "concrete". That holds for buildings; concrete towers and chimneys have 0.03, steel stacks 0.012 to 0.04.
- Mode shape: "lattice" has the exponent 2.0; the print has 2.5 for lattice towers and 2.0 for other towers and chimneys.
- Concreting 3.0 kN/m²: P9 Table 4.2 gives 0.75 to 1.5 kN/m² **plus** formwork and fresh concrete. The row has no slab thickness, so 3.0 is too small for thick slabs.
- E17.01 gives 750 kN for urban roads; P10 Table 4.1 has 500 kN there and 750 kN for rural roads. Too strict, and rural roads are missing.
- T_max is lowered by 0.5 K per 100 m; P4 Annex A allows 1.0 K. Too strict.

### Not compared
Annex BB of 1-2, wind Tables 7.6 to 7.16 and 7.3a, 7.3b, 7.5, Annex E tables of 1-4, fatigue tables of parts 2 and 3, densities of stored goods, and the dust formulas (EN 14491, no print at hand).

## Shared changes needed (coordinator)
**Changes 1 to 6 and the values of the second round are in `registry-en1991.patch`. Apply it together with the live code:** with only one of the two, rows that read these values refuse to give a result.
1. `ndp.en1991.e11.na-table`, German: B1 2.0/2.0; B2 3.0/3.0; C4 5.0/7.0; D1 2.0/2.0; D3 5.0/7.0; T1 3.0/2.0; T2 5.0/2.0. EN: C3 5.0/4.0; C4 5.0/7.0. **Without this `registry_tables_hold_exactly_the_values_the_checks_use` is red.**
2. `ndp.en1991.1-1.c3-choice`: 5.0, the recommended value.
3. `ndp.en1991.partition.band3`: no German value.
4. `ndp.en1991.3.test-static` 1.25 and `test-dynamic` 1.10: swapped today (P5 2.10). My texts and the oracle already say so.
5. `ndp.en1991.1-4.cpe.pitched0`, zones I and J at −5°: −0.6 instead of −0.3, second case +0.2 (P2 Table 7.4a); the clause must read "Table 7.4a".
6. `ndp.en1991.1-5.ksur-cool.1`: 0.6 instead of 1.1 (too strict today); `ksur-other` is no longer read.
7. Shared harness (`🔮️oracles/🏃️harness`, adapters sympy and numerical), `en1991.snow.roof-step-drift`: μ_s = 2 · 0.5 · 0.8 · b₁/l_s. My fixture row now expects 1.28 (before 0.4).
8. New rows to register: Table 7.4b (40 pairs), Table 6.2 types 2 and 3, the altitude bounds 800 and 1,100 m, category F up to 20 m². They are constants in `⚖️checks/🧱️parts` until then.

## Listed, not fixed
**Possibly unsafe**
- Construction load "storage" 0.2 kN/m²: P9 Table 4.1 gives it as a minimum **for bridges** only; for buildings the project must state it.
- Load on construction stages in Germany: P7 Table NA.B.5 gives reduced wind pressures by duration; the row stays open.
- German bridge wind (P7 Annex NA.N) and canopies (Annex NA.V) are not modelled; the rows use the EN method.
- The factor 2.3 for exceptional snow is not in P7: the annex leaves it to the authorities. Its registry row names the annex as source.
- E2.17 shows traction and braking for LM71 with α = 1 only.
- German LM1 factors are 1.0 in the registry; from memory the German annex has larger ones. The rows stay open.
- Crane wheel loads by class (50 to 250 kN) have no source; EN 1991-3 derives them from the crane.
- E3.02 has no input for the crab position, so it can only give the mean wheel load; the text says so. Test load E3.04: φ₆ is named, not multiplied.
- Silo: filling eccentricity above 0.25 d_c, hopper pressures and the full patch formula are not evaluated (the rows say so); μ ≤ tan φ_i is not checked.
- Partitions are checked against the lightest wall band only (the text says so); the wall load is no input.
- E12.04: unprotected steel needs k_c = 13.7·O; named in the text, no input.
- A wind face whose id matches no roof takes the first roof of the document.
- Terrain change uses procedure 1. Procedure 2 asks for longer distances above about 10 m height.

**Too strict**
- Drift at obstructions, EN: cap 4.0; P3 6.2 says 2.0. The cap 4.0 belongs to 5.3.6.
- Sliding snow uses 0.8 for every upper pitch; EN allows μ₁(α) above 30°.
- Partition allowance is also asked for at q_k ≥ 5 kN/m² (not needed in Germany).

**Now possible:** Tables 7.3a, 7.3b and 7.5 are readable in P2, so the open rows for monopitch and hipped roofs can be closed.

## Golden scene `🎬️scene/…/🏛️scene/🔣️.json`
Decision: **accept the new content, do not go back.** I compared the committed file with the one the run produced (site log of 12:58), 13,413 fields each. The differences are the intended ones: singular and decimal comma, German names, wind zone ids with their face, temperatures in kelvin, silo pressures from extreme values, reduced floor loads. One of them was wrong: the silo wall friction (8.48 instead of 8.66 kN/m²), which led to number 13. The file therefore must **not** be taken from that run; it has to be written by a run of the corrected state with `SEMIO_UPDATE_GOLDEN=1`.

## Read and not read
- Read completely: all check formulas (`⚖️checks/🧱️parts`), all row checks (main file, collections, wave 3, hazards, rail and silo rows except the end of the derailment row, crane and silo, bridge effects, hipped roofs) and all catalogue evaluators.
- Read in part: scene, diagrams, windows (only where they repeat a calculated value).
- Not read: Annex BB reliability formulas, schema, import and export.
- Compared with print and missing documents: see "Tables read in print".

## Orography factor and SQLite limits (25 December)
- Vortex shedding used the entered c_o as it stood; the pressure rows already used at least 1. With c_o = 0.5 the onset velocity 1.25 v_m was halved, so v_crit could exceed it and the row could read as covered (basis open). Now every wind row uses `part_1_4::site_orography` (at least 1), the scene as well.
- A negative or non-finite c_o is refused under `orographyFactor` for wind faces, wind bridges and slender elements; no wind row is calculated with it. c_o = 0 still leaves the row open as a forgotten entry.
- New Rust test `an_orography_factor_below_zero_is_refused_and_one_below_one_lowers_no_wind`, and the same assertions in the self-check of the outcome oracle. The Rust part is not compiled.
- The document table has 195 columns (counted from the schema with SQLite); `MAX_TABLE_COLUMNS` said 192. Preflight and admission read this one constant.

## First run of the new state, 28 reds (25 December)
No red showed a load on the unsafe side. Causes and changes:

| Red | Cause | Change |
|---|---|---|
| fold of units, retained session, edit read by another unit, number outside its bound | same rows, same values, other order: the full evaluation puts crane hoists to rotating machines before the roof surfaces, the units put them after the derailment cases | order of the units; reads unchanged (`every_unit_declares_all_it_reads` passed) |
| E4.03 row and oracle | oracle and committed row still held the old factors 1.15 and 1.2, so they agreed with each other; an integration of the Janssen equation gives the Rust values (33 570.81 Pa, 84 799.56 N/m) | oracle and row |
| E16.03 | the pin was the European value; German annex K = 0.1, n = 1 gives 20.6805 m/s | both annexes pinned |
| E4.05 patch load | pin with the old 0.2 and old factors; 0.21 x 41 053.67 Pa = 8 621.27 Pa | pin |
| snowZone 1a, 2a | the test compared texts after deleting the value, and "1" also occurs in numbers; in the European document the zone is not read. German loads at 150 m: 0.65 / 0.8125 / 0.85 / 1.0625 / 1.10 kN/m2 | test deletes both values on both sides |
| E14.01 zone 1a | lookup by path takes the first "zone" of any kind; shared code | `case-input-kind.patch` |
| crane test loads | pins swapped; 1.25 static, 1.10 dynamic (EN 1991-3, 2.10) | pins |
| silo rows missing | the example claims no silo | test claims it |
| E12.05 | the traced documents had no fire whose flame stays below the ceiling | such a fire added |
| inert inputs | crane and silo not claimed in the bridge example; German inputs and the duration (the maximum temperature governs) in the European fire example | lists |
| three zero-entry tests, parametric-fire-pass | category B1 does not exist in the European table; the showcase roof surface has no face | example data: category B in ten European documents, Q_k 6.43 kN in eight of them |
| stage wind, E11.07 | false alarm: "4.2, K" read as a number with the unit kelvin, "(Tabelle 6.6)" as a number | formula reference moved to the end, test reads the bracket |
| E11.05 | category F has 0.5 kN/m in the German table | test uses category Z |
| bridge-showcase DSL | older than the showcase fixture | asset written by hand; do not take the reprinted one |

## Second run, 6 reds, and negative entries (25 December)
Run of 03:01 to 03:19: 440 passed, 6 failed. Changes below are in live, parsed, **not compiled and not run**.

| Red | Cause | Change |
|---|---|---|
| packs: `regen_dsl_and_pack_assets_match_the_codecs_or_bless`, and `every_pack_and_json_twin_equals_the_dsl_document_of_its_example` in the integration and examples binaries | the packs of multi-fail-noncompliant and de-office-compliant are of 20 December; the renewal run ended with exit code 101 (examples crate without the feature `semio-framework-value/testkit`) | none in the code: renew with the `regen_...` test of the main crate |
| `golden_scene_matches_committed_bytes` | fixture older than the state | renewed; the live file equals the output of this run |
| `every_offered_choice_of_every_picker_is_stored_by_its_mutation` | `case-input-kind.patch` was missing in the frozen tree; live has it | none |
| `an_assumed_value_of_zero_fails_its_row`, falling load | the row gives no verdict on purpose (EN 1991-1-6, 4.12 sets no value; `wave_6_collections_...` pins the same) | the test expects the open row and a remedy on `assumedForce` |

**Negative entries.** The field itself was always refused, but other rows still calculated with it. No row passed. Now no row is calculated with such an entry:
- `railAlpha`, also any other value that is not one of the eight admissible ones: rail load groups, rail derailments
- `magnitude` of a construction load: the total of its stage
- `deadLoad`, `imposedLoad`: ties; `ventPressure`: gas explosion
- `parapetHeight`: bridge wind; `mixedTerrainDistance`: wind faces and bridge wind; `z`: wind pressure of the face
- `pitchDeg`, `driftObstructionHeight`: roof snow and snow guard
- `siloEccentricity`, `siloHopperAngleDeg`: all silo rows

The probe names 11 rows. Ten follow from `railAlpha` in the showcase (four rows in each of two load groups, two derailment rows). The eleventh is probably `silo-eccentricity`; the probe list itself was not at hand. New test: `a_negative_entry_is_refused_and_lowers_no_demand` (14 cases).

**The list of unsafe points is not empty.** Read again in the code on 25 December: numbers 1 to 39 were fixed earlier. These are still as listed: densities of hardwood 8.0, glulam 4.2, natural stone 27.0, mortar 21.0, asphalt 23.0; mode exponent 2.0 for lattice; storage 0.2 and concreting 3.0 kN/m²; the factor 2.3 for exceptional snow; E2.17 without α. The other entries under "Different, not changed", "Possibly unsafe" and "Not compared" were not touched either. All 716 registry values are unverified, so rows that rest on them are never a plain pass.

## Needed next
One build slot: type check, then the tests of schema, checks, inferences, scene and editor, after the shared changes 1 to 5. Expected red until the golden run: only `golden_scene_matches_committed_bytes`; until `harness-roof-step-en1991.patch` is applied also the harness row for the roof step (change 7). The derailment adapter is done; the committed rows already expect 112 and 135.52 kN/m.
