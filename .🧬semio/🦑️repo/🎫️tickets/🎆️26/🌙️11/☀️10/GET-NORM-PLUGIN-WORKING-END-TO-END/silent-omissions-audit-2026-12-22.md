# Silent omissions audit of the norm plugin (2026-12-22)

Question: where does a missing, empty or zero input make a load, demand, reduction or whole check disappear without telling the user.

Method: pattern search over the Rust sources of each norm, then reading the code around the candidates. Nothing was built or run, so every hit is a reading of the code and is not reproduced by a test. No norm was read completely. Line numbers are those of 2026-12-22 in a shared worktree and may drift.

Base path of every entry: `✏️s/🔌️plugins/📕️norm/🗿️artifacts/<norm>/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/`. File names are the folder of the `🦀️.rs` file below that base.

Proposed behaviour in all cases, unless stated otherwise: emit the check anyway with status `fail` (input error) or `unverifiedBasis`, naming the field, with an English and German remedy. A zero that legitimately means "none" must be said in a `notApplicable` text.

## Counts

| Norm | Unsafe | Safe |
|---|---|---|
| EN 1990 | 4 | 0 |
| EN 1991 | 2 | 0 |
| EN 1992 | 6 | 0 |
| EN 1993 | 13 (grouped by check family) | 0 |
| EN 1994 | 3 | 0 |
| EN 1995 | 8 | 0 |
| EN 1996 | 1 | 0 |
| EN 1997 | 4 | 0 |
| EN 1998 | 8 | 0 |
| EN 1999 | 1 | 0 |
| DIN 4108 | 2 | 0 |
| DIN V 18599 | 0 | 0 |
| DIN EN 16798 | 2 | 0 |
| ISO 16757 | 0 | 0 |
| VDI 3805 | 0 | 0 |

"Safe 0" means no safe-side omission was recorded. Conservative fallbacks that were seen are listed per norm and not counted.

## Most serious

1. EN 1995 `⚖️timber/🌉️bridge-and-connections:156-157`: a connection without action rows disappears with all its checks.
2. EN 1992 `💡️inferences/⚖️checks/📋️members/🏗️resistance-and-serviceability-checks:270`: a flat slab without a `punching` block gets no punching check.
3. Same file `:52-59` (and `:250`): torsion with no usable stirrups loses the link, longitudinal and compression-chord checks.
4. EN 1993 `💡️inferences/⚖️checks/🧱️member-checks:144-147`: buckling length 0 gives chi = 1.
5. DIN 4108 `💡️inferences/⚖️checks/🧮️resistance-helpers:91`: lambda 0 gives infinite thermal resistance and U = 0.

## EN 1990

Read: parts of `💡️inferences` (serviceability, rail SLS, material and geometry, compliance evaluation, A2 bridge limits, missing-effect notices). Members without effect rows or without non-zero actions are reported correctly.

- `💡️inferences/🚆️rail-and-frame-sls:43`, `bridgeSls.lineSpeed = 0`: drops twist by speed, dynamic-need flag, resonance and end rotation. Unsafe. The function returns with no result.
- Same file `:177`, `deckMass = 0` (frequency and span given, dynamic analysis required): drops the resonance acceleration check. Unsafe. The dynamic-need check only warns for a missing frequency, not for a missing mass.
- `💡️inferences/📐️material-geometry-analysis:16`, `materialStrengthK = 0` or `materialPartialFactor = 0` with a declared design strength: the check X_d <= eta X_k / gamma_m vanishes. Unsafe. No result at all.
- `💡️inferences/🚆️rail-and-frame-sls:119`, `storeyHeight = 0` with a non-zero storey drift (same for the frame row): drift check vanishes. Unsafe. `continue` without a result.

## EN 1991

Read: crane, rail, footbridge, roof, stage and hazard check entries in part; the parapet fix (`🧱️collection-checks:193`). Most rows use `first_non_positive` and report bad input, as do crane classes.

- `💡️inferences/🛤️bridge-effects-checks:104`, `footbridges.naturalFrequency = 0`: the comfort-verification trigger disappears. Unsafe. No `else`. Proposed: refuse a non-positive frequency like `loadedLength`.
- `💡️inferences/⚖️checks/🧱️parts:1055,1064,1070` (used by `💡️inferences/🦀️.rs` around line 570) and `💡️inferences/🚂rail-silo:115`, `bridgeSpan = 0` on a bridge: tandem moment and other span effects become 0 and pass; the rail longitudinal force check is omitted. Unsafe. Nothing validates the span.

## EN 1992

Read: member resistance and serviceability, slenderness, fire, bridge, liquid-retaining and anchor evaluation; design effects in part. No positivity check of member geometry was found. Missing ULS actions, anchor actions and grades are reported.

All in `💡️inferences/⚖️checks/`:

- `📋️members/🏗️resistance-and-serviceability-checks:270`, FlatSlab with `punching = None`: no punching check even with a punching force. Unsafe. No `else`.
- Same file `:52-59`, torsion `t_ed != 0` with stirrups missing or spacing or diameter 0: torsion link, longitudinal and compression-chord checks vanish (`:250` `continue`); only crushing and interaction remain. Unsafe.
- `📋️members/🧱️slenderness-prestress-and-ductility-checks:46`, column or wall `buckling_length <= 0`: no second-order check. Unsafe.
- `🧮️design-effects` (line effects use `span.max(1e-6)`), span 0 with `use_fem = false`: moments and shear near 0 pass; deflection checks omitted. Unsafe.
- `📋️members/🔥️fire-anchorage-bridge-and-liquid-checks:115-132`, bridge member with `bridge_sigma_c = 0` and `bridge_delta_sigma_s = 0`: both bridge checks absent. Unsafe.
- Same file `:154`, liquid-retaining member with `tightness = None` (and `liquid_sigma_s = 0` gives w_k = 0): no tightness check or a trivially passing one. Unsafe. `Some(TC0)` notifies, `None` does not.

## EN 1993

Read: parts of `💡️inferences/⚖️checks`. Only duplicate ids and dangling references are checked for rows; members without actions, missing SLS and hollow-section routing are reported. A declared row with a zero in it produces no check and no notice in these families (all unsafe, all in `💡️inferences/⚖️checks/`):

1. Weld groups: `🔗️special-checks/🧵️weld-group-checks:22` (throat, depth, f_u, beta_w or shear 0).
2. Fasteners: `🪛️fastener-checks:19,80`.
3. Plates and foundation blocks: `🧩️plate-checks:74,86,98-105,236-241`.
4. Built-up members: `🪜️built-up-checks:26,33,72`.
5. Hollow joints: `🕳️hollow-joint-checks:37`.
6. Storey stability: `🌐️storey-checks:77,92` (vertical load, height, bracing load or length 0).
7. Restraints: `🧷️restraint-checks:81,115,231` (design moment or length 0 removes the LTB restraint checks).
8. Special parts: `🔭️special-parts-checks:547` (panel shear), `:1189` (bridge fatigue), `:1316` (piles), `:1383` (crane runway: wheel load or web thickness 0 removes the whole crane check).
9. Annex blocks: `🏛️annex-block-checks:20,124,184,220,259,306` (external pressure, stiffened plate, corrugated shear, deck, orthotropic, purlin).
10. Joint rows: `🔩️joint-row-model:138` (incomplete end plate gives no component checks).

Other:

11. `🧱️member-checks:144-154` with `📏️parts:303,319,360`: `buckling_length_y/z = 0` gives chi = 1; `ltb_length` and `ltb_restraint_spacing` both 0 give chi_LT = 1. Proposed: fall back to the member length or fail.
12. `🔗️special-checks/⏳️fatigue-fire-and-thin-walled-checks:10-30`: empty spectrum and short history give damage 0, pass.
13. `🔗️special-checks/⏳️stress-range-checks:39`: thickness 0 sets the size factor to 1.0 (minor).

## EN 1994

Read: beam entry, columns in part, fire and bridge, report entry. Stud spacing, edge distance and end plate give proper `notApplicable` texts.

- `💡️inferences/🧮️compliance/🏗️beams:347-366`: a permanent load below the own weight (including none) is only mentioned in the explanation of passing checks; the self-weight is not added. Unsafe. Proposed: add it, or raise a warning result.
- `💡️inferences/⚖️checks:415` (`accumulate`) and `:399` (`accumulate_column`): a beam, column or slab without actions has all effects 0 and passes. Unsafe. A search of the whole schema finds no empty-actions notice.
- `💡️inferences/⚖️checks:927,971`: `col.length_m.max(0.1)` turns length 0 into a stocky column. Unsafe.

## EN 1995

Read: `⚖️timber` structure and members, load combinations, bridge and connections, material factors, key entities. Diaphragm, truss, bracing and deck with zero geometry do fail. All unsafe, all in `⚖️timber/`:

1. `🏗️structure-and-members:380`: `bearing_length_m = 0` drops compression perpendicular to grain.
2. Same file `:314-315`: `buckling_length_y/z = 0` gives k_c = 1.
3. `span_m = 0`: self-weight not added (`🧮️load-combinations:427`), deflection 0 (`:530`, `:513`, structure `:434`), vibration omitted.
4. `🌉️bridge-and-connections:46`: `bridge_crowd_per_m2 = 0` gives no crowd load; fatigue, acceleration and deflection pass.
5. Same file `:26`: `bridge_n_obs * bridge_t_l_years = 0` is raised to one cycle; fatigue passes.
6. Same file `:156-157`: a connection with no actions returns no checks at all, spacing included.
7. Same file `:153`: `number`, `rows` or shear planes 0 is raised to 1, so a connection without fasteners has capacity.
8. `🌲️material-and-annex-factors` `parse_service_class`: any value other than 2 or 3 (0 and 4 to 255 are allowed by the schema) is service class 1, the most favourable.

Conservative: restraint spacing 0 falls back to the span.

## EN 1996

Read: `⚖️masonry` wall evaluation, detailing, conformance, catalogue cases. Missing load cases, fire REI, lateral action and lintels are reported.

- `⚖️masonry` evaluate-wall `🔥️fire-durability-and-reinforcement:293-327`: basement wall with `soil_height_m = 0` and no `h_k_earth_n` passes the earth-pressure check with M_Ed = 0; catalogue case M-34 is skipped (`📇️masonry-catalogue/🧮️document-cases/🧰️members:278`). Unsafe. This is the parapet pattern. Proposed: input error "basement wall needs soil height or earth force".

## EN 1997

Read: candidate sites in entity, lateral, seismic, project, pile and catalogue-case checks. Footings without load cases, missing pore pressure, seismic walls without equilibrium and consolidation inputs for GI-10 are reported. All in `💡️inferences/⚖️checks/`, all unsafe:

- `🌋️lateral-and-seismic-checks:33,46`: pile with a head load but `bendingStiffnessEi = 0` or `horizontalSubgradeModulus = 0` has no lateral deflection check (PILE-04); EI = 0 also removes buckling (PILE-07).
- `🧾️entity-catalogue-cases:203`: oedometer row with compression index and stress increment but `voidRatio = 0` (or a zero layer thickness): settlement checks SLS-02 and SLS-03 vanish.
- Same file `:274`: dynamic pile tests declared but mean or minimum 0, or minimum above mean: PILE-08 vanishes.
- Same file `:236`: declared well with `permeability = 0` or water depth 0: DEW-01 vanishes.

## EN 1998

Read: candidate sites in geotechnical details, liquefaction, part evaluators, part details, assessment checks and building details. Tower, silo, tank and storey-force checks were hardly read. All in `💡️inferences/`, all unsafe:

1. `🌊️geotechnical-details:18`: liquefaction data partly filled (for example blow count given, magnitude 0): the layer is "not described" and no result appears. All four zero may stay silent only with a `notApplicable` text.
2. Same file `:257` and `🫧️liquefaction-checks:33`: one soil-profile layer without unit weight or thickness, or magnitude 0, drops every per-layer liquefaction and spreading check.
3. `🌊️geotechnical-details:122`: footing with `bearing_n_max_n = 0` or friction angle 0: the Annex F bearing check vanishes.
4. Same file `:167` and `🫧️liquefaction-checks:119`: foundation pile with any of diameter, length, modulus or subgrade 0: all pile checks vanish.
5. `🪨️part-details:200`: bridge with `pier_height_m = 0` or `pier_moment_rd_nm = 0`: no capacity-design shear check.
6. `🏚️assessment-checks:30`: shear demand entered but section data incomplete (`RcMember::of` returns `None`): no cyclic shear check, although a zero demand does get a text.
7. `🌍️full-seismic-check/🧩️building-details:147`: `jointGapM = 0` next to another building skips the seismic joint check; touching buildings are the worst case.
8. `⚖️part-evaluators:477,632` (and `:555`): foundation checks with no resolvable supported building or no storeys use zero shear, moment and weight, and bearing passes.

## EN 1999

Read: member, connection, fire and fatigue, entity and section-property candidates. Buckling and LTB lengths of 0 fall back to the member length; uncovered fire actions are reported.

- `💡️inferences/⚖️checks/📏️parts:193` (`uls_combinations_by`): a member without actions is verified with zero effects and passes. Unsafe. The only hint is the note that self-weight is not covered (`🧱️member-checks:60`).

## DIN 4108

Read: resistance helpers, part 2, 4, 6 and supplement 2 candidates, integrity in part. Empty element lists, empty layer stacks and zones without opaque elements are reported.

- `💡️inferences/⚖️checks/🧮️resistance-helpers:91,104`: layer `lambda = 0` gives infinite R and U = 0; a segment with fraction or lambda 0 is skipped. The schema sets no minimum, and the design-value check (`📊️part-4-design-values:82`) passes 0. Unsafe.
- `💡️inferences/⚖️checks/🧱️part-2-minimum-insulation:542`: a zone whose windows are envelope elements and not `zone.windows` gets `notApplicable` "no windows", although `s_vorhanden_with_elements` would count them. Unsafe; the notice is wrong. Proposed: gate on both sources.

## DIN V 18599

Read: balance model, derived balance, document evaluation, reference helpers in part. No hit: replaced or missing inputs are listed by the balance input basis, dangling zone references and the missing residential hot-water profile are reported.

## DIN EN 16798

Read: zone evaluation and ventilation evaluation candidates.

- `💡️inferences/⚖️checks/🏠️zone-evaluation:476`: `co2Ppm = 0` gives a CO2 rise of 0 and passes. Unsafe. A concentration below outdoor is implausible input and should be refused.
- Same file `:615`: `noiseDb = 0` passes the noise limit. Unsafe (minor).

## ISO 16757 and VDI 3805

Read: only the pattern hits and a few sites. These are catalogue conformance rules without load effects. No confirmed hit.

## Uncertain (not counted)

- EN 1991: `localFire.ceilingHeight = 0` is documented as "no ceiling"; thermal bridge class that yields no range (`🌪️wave3-checks:289`).
- EN 1992: prestress area 0 with a force; anchor `c1 = 0` or `h_ef = 0` dropping one action component; no bars ending the fire resistance.
- EN 1993: bolt-group IC view (`🔩️bolt-group-ic-checks:25`); stress-range concentration 0 and the silent `derive` failure (`:52`).
- EN 1994: fatigue cycles 0; default fire load ratio 0.65.
- EN 1995: `k_def` fallback to 0 (looks unreachable).
- EN 1996: shear wall with `in_plane_shear_n = 0` dropping cases; soil density 0.
- EN 1997: `seismic_kh = 0` on a wall in a seismic project; soil layers not reaching the wall toe skip RW-12 and HYD-02/03.
- EN 1998: chord-rotation row with nothing entered returns without a text (`🪨️part-details:62`); `beam_moment_sum_nm = 0` skips the node check while the joint rows report it.
- EN 1999: fatigue `n_cycles = 0` or stress range 0 passes; bolt rows 0 raised to one bolt.
- DIN 4108: thermal bridge with `length_m = 0` adds nothing.
- DIN V 18599: element area or U value 0, zone volume 0.
- DIN EN 16798: occupants and floor area both 0 give a required airflow of 0.
- VDI 3805: a non-numeric value in a native record skips the range check (`🧱️sheet-checks/🔥️heat-generator-and-operative-sheet-checks:270`); attribute entries are checked separately.

## Not covered

- No execution: hits are not reproduced by tests, and whether the UI or a mutation refuses the zero before evaluation was checked only where stated (schema minimums were not surveyed for every norm).
- UI, adapters, mutations, importers and the catalogue calculators (which mostly refuse non-positive inputs) were not audited.
- Safe-side omissions were not searched systematically.
