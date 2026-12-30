# Refusal texts of EN 1997 (draft, 23 December 2026)

60 places, generated from `en1997-refusal-texts.json`, which holds the same rows. Paths are relative to `🧬️schema/💡️inferences/⚖️checks`. Placeholders and codes follow `refusal-type-guide-2026-12-23.md`. **Installed on 23 December; the code is now the source, line numbers here are those before the installation.**

## By hand, not in the JSON

| Place | Text today | Becomes |
|---|---|---|
| `📇️catalogue/🦀️.rs`, `choice()` | three texts, for two, three or more choices | one `Refusal::not_offered(key, value)` |

Also by hand, although in the JSON:

- `count()` (`📇️catalogue/🦀️.rs`): `Refusal::out_of_range(key, f64::from(range.0)..=f64::from(range.1))`, so the limits come from the deciding value.
- GI-17, three places: name `p1`, `q1` for triaxial tests, else `sigma1`, `tau1`.
- HYD-02, exit gradient: name the inputs it is calculated from when `i_exit` is empty.
- Limits that stand as numbers in the evaluator (0.5 degrees in GEO-F01 and GEO-F03, 1 in PILE-12, two or three points in the series): the sentences for the angle give no number; the others repeat it. Give them a constant when the sites are converted.

## `📇️catalogue/⚓️walls-and-anchors/🦀️.rs`

| Line | Checks | Code | Fields | English | German | Note |
|---|---|---|---|---|---|---|
| 52 | RW-07 | `geometry.no-equilibrium` | `h`, `gamma`, `phi_deg`, `q` | No embedment gives equilibrium with these inputs: {label} | Mit diesen Eingaben hält keine Einbindetiefe das Gleichgewicht: {label} |  |
| 79 | RW-07 | `geometry.prop-depth` | `prop_depth`, `h` | The support must lie above the dredge level; check {label} | Die Stützung muss über der Baugrubensohle liegen; zu prüfen: {label} |  |
| 134 | ANC-01 | `input.missing` | `ra1` | Enter at least one pull-out resistance from the suitability tests: {label} | Mindestens einen Herausziehwiderstand aus den Eignungsprüfungen angeben: {label} |  |
| 171 | ANC-03 | `geometry.no-equilibrium` | `theta_deg`, `phi_deg`, `x_m`, `z_m`, `t_w` | The forces on the lower slip plane have no common solution with these inputs: {label} | Die Kräfte an der tiefen Gleitfuge haben mit diesen Eingaben keine gemeinsame Lösung: {label} |  |
| 191 | ANC-04 | `input.out-of-range` | `e_t`, `a_t` | Both must be greater than 0: {label} | Beide müssen größer als 0 sein: {label} | group() may already name the missing one |
| 207 | DEW-01 | `geometry.well-level` | `h_well`, `h_aquifer` | The water level in the well must be below the undisturbed level; check {label} | Der Wasserstand im Brunnen muss unter dem ungestörten Wasserstand liegen; zu prüfen: {label} |  |
| 224 | DEW-02 | `geometry.pit-level` | `h_well`, `h_aquifer` | The water level in the pit must be below the undisturbed level; check {label} | Der Wasserstand in der Baugrube muss unter dem ungestörten Wasserstand liegen; zu prüfen: {label} |  |

## `📇️catalogue/⛰️slopes/🦀️.rs`

| Line | Checks | Code | Fields | English | German | Note |
|---|---|---|---|---|---|---|
| 148 | SLOPE-01, SLOPE-01B, SLOPE-02, SLOPE-05 | `geometry.slip-circle` | `xc`, `yc`, `r` | The slip circle does not cut the slope, or no factor of safety exists for it; check {label} | Der Gleitkreis schneidet die Böschung nicht, oder es gibt für ihn keinen Sicherheitsbeiwert; zu prüfen: {label} | two places |
| 361 | SLOPE-06 | `geometry.no-equilibrium` | `xc`, `yc`, `r` | For this slip circle no inclination of the interslice forces satisfies both moment and force equilibrium; check {label} | Für diesen Gleitkreis erfüllt keine Neigung der Lamellenkräfte zugleich das Momenten- und das Kräftegleichgewicht; zu prüfen: {label} |  |
| 373 | SLOPE-01, SLOPE-01B, SLOPE-02, SLOPE-05 | `geometry.slip-circle` | `xc`, `yc`, `r` | The slip circle does not cut the slope, or no factor of safety exists for it; check {label} | Der Gleitkreis schneidet die Böschung nicht, oder es gibt für ihn keinen Sicherheitsbeiwert; zu prüfen: {label} | two places |

## `📇️catalogue/🌊️seepage/🦀️.rs`

| Line | Checks | Code | Fields | English | German | Note |
|---|---|---|---|---|---|---|
| 27 | HYD-03 | `geometry.flow-net` | `delta_h`, `d_embed`, `t_layer` | The flow net needs a water level difference above 0 and a layer thicker than the embedment; check {label} | Das Strömungsnetz braucht einen Wasserstandsunterschied über 0 und eine Schicht, die dicker als die Einbindetiefe ist; zu prüfen: {label} |  |

## `📇️catalogue/🏛️foundations/🦀️.rs`

| Line | Checks | Code | Fields | English | German | Note |
|---|---|---|---|---|---|---|
| 72 | GEO-F01 | `input.out-of-range` | `phi_k_deg` | “{label}” is too small for the drained bearing resistance; use the undrained check GEO-F02 instead | „{label}“ ist für den dränierten Grundbruchwiderstand zu klein; stattdessen den undränierten Nachweis GEO-F02 verwenden | limit 0.5 applies to the design angle |
| 92 | GEO-F01 | `resistance.horizontal-exceeds` | `hb_d`, `hl_d`, `v_d` | The horizontal load is larger than the base can take together with the vertical load; check {label} | Die Horizontallast ist größer, als die Sohle zusammen mit der Vertikallast aufnehmen kann; zu prüfen: {label} |  |
| 111 | GEO-F02 | `resistance.horizontal-exceeds` | `hb_d`, `hl_d`, `cu_k` | The horizontal load is larger than the undrained strength of the ground allows; check {label} | Die Horizontallast ist größer, als die undränierte Scherfestigkeit zulässt; zu prüfen: {label} |  |
| 121 | GEO-F03 | `input.out-of-range` | `phi_k_deg` | “{label}” is too small for the method of DIN 4017 | „{label}“ ist für das Verfahren nach DIN 4017 zu klein | limit 0.5 applies to the design angle |
| 134 | GEO-F03 | `input.inconsistent` | `hb_d`, `hl_d`, `v_d` | In DIN 4017 the horizontal load must stay smaller than the vertical load; check {label} | Nach DIN 4017 muss die Horizontallast kleiner als die Vertikallast bleiben; zu prüfen: {label} |  |

## `📇️catalogue/💧hydraulics/🦀️.rs`

| Line | Checks | Code | Fields | English | German | Note |
|---|---|---|---|---|---|---|
| 22 | HYD-02 | `input.missing-any` | `lv1`, `lh1`, `i_exit`, `d_embed` | Enter at least one of these: {label} | Mindestens eine dieser Eingaben angeben: {label} | same as Refusal::missing_any |
| 26 | HYD-02 | `input.out-of-range` | `i_exit` | The exit gradient must be greater than 0; check {label} | Das Austrittsgefälle muss größer als 0 sein; zu prüfen: {label} | name delta_h or d_embed instead when i_exit is calculated |

## `📇️catalogue/📉️settlement/🦀️.rs`

| Line | Checks | Code | Fields | English | German | Note |
|---|---|---|---|---|---|---|
| 88 | SLS-01 | `series.lengths` | `h1`, `e1` | Enter at least one layer, each with both values: {label} | Mindestens eine Schicht angeben, jede mit beiden Werten: {label} |  |
| 155 | SLS-03 | `input.order` | `t1`, `t2` | The second time must be later than the first; check {label} | Der zweite Zeitpunkt muss nach dem ersten liegen; zu prüfen: {label} |  |

## `📇️catalogue/🔬️investigation/🦀️.rs`

| Line | Checks | Code | Fields | English | German | Note |
|---|---|---|---|---|---|---|
| 44 | G-01 | `series.lengths` | `h1`, `gamma1` | Enter at least one layer, each with both values: {label} | Mindestens eine Schicht angeben, jede mit beiden Werten: {label} |  |
| 68 | G-01 | `geometry.depth` | `z`, `h1` | The depth lies below the last entered layer; check {label} | Die Tiefe liegt unter der letzten eingegebenen Schicht; zu prüfen: {label} |  |
| 79 | G-02, GI-13 | `input.missing` | `x1` | Enter at least one sample value: {label} | Mindestens einen Probenwert angeben: {label} |  |
| 160 | GI-02 | `input.inconsistent` | `qc`, `sigma_v0`, `fs` | The cone resistance must be larger than the overburden stress and the sleeve friction above 0; check {label} | Der Spitzenwiderstand muss größer als die Überlagerungsspannung sein und die Mantelreibung größer als 0; zu prüfen: {label} |  |
| 219 | GI-10 | `series.lengths` | `e1`, `sigma1` | Enter at least three load steps, each with both values: {label} | Mindestens drei Laststufen angeben, jede mit beiden Werten: {label} |  |
| 262 | GI-11 | `series.lengths` | `p1`, `q1` | Enter at least two points, each with both values: {label} | Mindestens zwei Punkte angeben, jeden mit beiden Werten: {label} |  |
| 271 | GI-12 | `series.lengths` | `sigma1`, `tau1` | Enter at least three points, each with both values: {label} | Mindestens drei Punkte angeben, jeden mit beiden Werten: {label} |  |
| 295 | GI-17 | `series.lengths` | `p1`, `q1`, `sigma1`, `tau1` | Enter at least three points, each with both values: {label} | Mindestens drei Punkte angeben, jeden mit beiden Werten: {label} | by hand: p1 and q1 when triaxial, else sigma1 and tau1 |
| 296 | GI-17 | `series.regression` | `p1`, `q1`, `sigma1`, `tau1` | The regression needs at least three points at different stresses: {label} | Die Regression braucht mindestens drei Punkte bei verschiedenen Spannungen: {label} | by hand: keys as in the line above |
| 297 | GI-17 | `series.regression-scatter` | `p1`, `q1`, `sigma1`, `tau1` | The points scatter too much for a cautious estimate; check or add points: {label} | Die Punkte streuen für eine vorsichtige Schätzung zu stark; Punkte prüfen oder ergänzen: {label} | by hand: keys as above |
| 331 | GI-16 | `input.order` | `r1`, `r2`, `h1`, `h2` | The second observation well must be farther away and show a higher water level than the first; check {label} | Die zweite Messstelle muss weiter entfernt sein und einen höheren Wasserstand zeigen als die erste; zu prüfen: {label} |  |

## `📇️catalogue/🦀️.rs`

| Line | Checks | Code | Fields | English | German | Note |
|---|---|---|---|---|---|---|
| 56 | all | `input.missing` | `{key}` | The input “{label}” is missing | Die Eingabe „{label}“ fehlt | same as Refusal::missing(key) |
| 63 | all | `input.missing` | `{key}` | The input “{label}” is missing | Die Eingabe „{label}“ fehlt | same as Refusal::missing(key) |
| 105 | all | `input.out-of-range` | `{key}` | “{label}” must be greater than 0{unit} | „{label}“ muss größer als 0{unit} sein | same as Refusal::out_of_range(key, (Excluded(0.0), Unbounded)) |
| 110 | all | `input.whole-number` | `{key}` | “{label}” must be a whole number | „{label}“ muss eine ganze Zahl sein |  |
| 111 | all | `input.out-of-range` | `{key}` | “{label}” lies outside its limits | „{label}“ liegt außerhalb seiner Grenzen | by hand: Refusal::out_of_range(key, f64::from(range.0)..=f64::from(range.1)) |
| 296 | all | `catalogue.unknown-entry` | - | The check {entry_id} does not exist | Den Nachweis {entry_id} gibt es nicht |  |

## `📇️catalogue/🧗️wall-sections/🦀️.rs`

| Line | Checks | Code | Fields | English | German | Note |
|---|---|---|---|---|---|---|
| 24 | RW-11 | `geometry.base-width` | `b`, `a_toe`, `t_stem` | The base must be wider than the toe and the stem together; check {label} | Die Sohle muss breiter sein als Sporn und Wandstiel zusammen; zu prüfen: {label} |  |
| 121 | RW-12 | `input.out-of-range` | `h` | “{label}” must be at most {HIGHEST_SCANNED_WALL_M}{unit} | „{label}“ darf höchstens {HIGHEST_SCANNED_WALL_M}{unit} betragen |  |
| 136 | RW-12 | `geometry.no-equilibrium` | `h`, `gamma`, `phi_deg`, `q` | Below the dredge level the passive pressure never reaches the active pressure with these inputs: {label} | Unter der Baugrubensohle erreicht der Erdwiderstand mit diesen Eingaben nirgends den aktiven Erddruck: {label} |  |
| 144 | RW-12 | `geometry.no-equilibrium` | `h`, `gamma`, `phi_deg`, `q` | No embedment gives equilibrium with these inputs: {label} | Mit diesen Eingaben hält keine Einbindetiefe das Gleichgewicht: {label} |  |
| 225 | RW-12 | `input.order` | `gamma_sat`, `gamma_w` | The saturated soil must be heavier than water; check {label} | Der gesättigte Boden muss schwerer als Wasser sein; zu prüfen: {label} |  |
| 239 | RW-12 | `geometry.prop-depth` | `prop_depth`, `h` | The support must lie above the dredge level; check {label} | Die Stützung muss über der Baugrubensohle liegen; zu prüfen: {label} | two places |
| 247 | RW-12 | `geometry.prop-depth` | `prop_depth`, `h` | The support must lie above the dredge level; check {label} | Die Stützung muss über der Baugrubensohle liegen; zu prüfen: {label} | two places |

## `📇️catalogue/🧱️earth-pressure/🦀️.rs`

| Line | Checks | Code | Fields | English | German | Note |
|---|---|---|---|---|---|---|
| 273 | RW-08 | `geometry.no-equilibrium` | `phi_deg`, `beta_deg`, `kh`, `kv` | With this earthquake load and ground slope the backfill has no limit equilibrium; check {label} | Bei dieser Erdbebeneinwirkung und Geländeneigung hat die Hinterfüllung kein Grenzgleichgewicht; zu prüfen: {label} |  |

## `📇️catalogue/🪵️piles/🦀️.rs`

| Line | Checks | Code | Fields | English | German | Note |
|---|---|---|---|---|---|---|
| 56 | PILE-01 | `input.missing` | `rm1` | Enter at least one measured resistance: {label} | Mindestens einen gemessenen Widerstand angeben: {label} |  |
| 78 | PILE-02 | `series.lengths` | `rb1`, `rs1` | Enter at least one profile, each with both values: {label} | Mindestens ein Profil angeben, jedes mit beiden Werten: {label} |  |
| 104 | PILE-03 | `input.missing-any` | `rt_k`, `rt1` | Enter at least one of these: {label} | Mindestens eine dieser Eingaben angeben: {label} | same as Refusal::missing_any |
| 189 | PILE-04 | `input.missing-any` | `k_s`, `ei`, `gamma`, `l`, `phi_deg` | Enter the bedding with the bending stiffness, or the soil weight with length and friction angle: {label} | Bettung mit Biegesteifigkeit oder Bodenwichte mit Länge und Reibungswinkel angeben: {label} | the second group also needs e, see group() |
| 201 | PILE-05 | `series.lengths` | `h1`, `sv1` | Enter at least one layer, each with both values: {label} | Mindestens eine Schicht angeben, jede mit beiden Werten: {label} |  |
| 215 | all | `input.whole-number` | `{key}` | “{label}” must be a whole number | „{label}“ muss eine ganze Zahl sein |  |
| 255 | PILE-08 | `input.missing` | `rm1` | Enter at least one resistance from the dynamic tests: {label} | Mindestens einen Widerstand aus den dynamischen Prüfungen angeben: {label} |  |
| 290 | PILE-09 | `input.no-table-value` | `concrete_class` | No elastic modulus is on record for this choice of “{label}”; enter the axial stiffness instead | Für diese Auswahl von „{label}“ ist kein Elastizitätsmodul hinterlegt; stattdessen die Dehnsteifigkeit angeben |  |
| 295 | PILE-09 | `resistance.load-exceeds` | `n`, `rs_max`, `rb_max` | The load is larger than shaft and base resistance together, so no settlement exists; check {label} | Die Last ist größer als Mantel- und Fußwiderstand zusammen, daher gibt es keine Setzung; zu prüfen: {label} | two places |
| 296 | PILE-09 | `resistance.load-exceeds` | `n`, `rs_max`, `rb_max` | The load is larger than shaft and base resistance together, so no settlement exists; check {label} | Die Last ist größer als Mantel- und Fußwiderstand zusammen, daher gibt es keine Setzung; zu prüfen: {label} | two places |
| 313 | PILE-10 | `series.lengths` | `ts1`, `tq1` | Enter at least two load steps with increasing settlement, each with both values: {label} | Mindestens zwei Laststufen mit zunehmender Setzung angeben, jede mit beiden Werten: {label} |  |
| 351 | PILE-11 | `series.lengths` | `p{j}_h1`, `p{j}_qs1` | Every layer of a profile needs both values: {label} | Jede Schicht eines Profils braucht beide Werte: {label} |  |
| 359 | PILE-11 | `input.missing` | `p1_h1`, `p1_qs1`, `p1_qb` | Enter at least one profile with these values: {label} | Mindestens ein Profil mit diesen Werten angeben: {label} |  |
| 368 | PILE-12 | `input.out-of-range` | `raft_depth_factor` | “{label}” must be less than 1 | „{label}“ muss kleiner als 1 sein |  |
| 370 | PILE-12 | `series.lengths` | `h1`, `e1` | Enter at least one layer below the equivalent raft, each with both values: {label} | Mindestens eine Schicht unter dem Ersatzfundament angeben, jede mit beiden Werten: {label} |  |
