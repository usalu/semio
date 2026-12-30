# Unverified basis audit (shared fault 9), 2026-12-22

## Counts

Python oracles: 1799 check-outcome rows of 10 norms evaluated before and after the fix, **0 rows changed**, 0 rows red before or after. No Python oracle reaches the shared family branch: every row id is reported by the norm's own oracle. The other 5 norms (din16798, din18599, din4108, iso16757, vdi3805) have no outcome rows.
The change therefore bites on the Rust side only (`pick_outcome`), which was not run (no cargo). Columns 3 and 4 are read from the source.

| norm | pass rows | family rows: change (cites unverified) | family rows: undecided | pass rows citing unverified | of these exact-id | pass rows undecided | pass rows with no builder found | read but not cited (functions) | Rust tests asserting Pass |
|---|---|---|---|---|---|---|---|---|---|
| en1990 | 85 | 0 | 13 | 12 | 12 | 34 | 9 ids | 0 | 1 |
| din18599 | 0 | 0 | 0 | 0 | 0 | 0 | 0 ids | 0 | 0 |
| en1997 | 106 | 0 | 0 | 5 | 5 | 22 | 30 ids | 1 | 0 |
| din16798 | 0 | 0 | 0 | 0 | 0 | 0 | 0 ids | 0 | 0 |
| en1991 | 71 | 0 | 0 | 0 | 0 | 16 | 16 ids | 1 | 1 |
| en1992 | 27 | 0 | 0 | 0 | 0 | 0 | 0 ids | 0 | 0 |
| vdi3805 | 0 | 0 | 0 | 0 | 0 | 0 | 0 ids | 0 | 0 |
| iso16757 | 0 | 0 | 0 | 0 | 0 | 0 | 0 ids | 0 | 0 |
| en1993 | 30 | 9 | 7 | 9 | 0 | 12 | 2 ids | 2 | 1 |
| en1994 | 55 | 0 | 0 | 0 | 0 | 0 | 0 ids | 0 | 0 |
| din4108 | 0 | 0 | 0 | 0 | 0 | 0 | 0 ids | 0 | 0 |
| en1996 | 129 | 0 | 6 | 79 | 79 | 32 | 0 ids | 0 | 0 |
| en1995 | 22 | 0 | 0 | 0 | 0 | 0 | 13 ids | 0 | 0 |
| en1999 | 56 | 0 | 0 | 3 | 3 | 13 | 35 ids | 4 | 0 |
| en1998 | 74 | 0 | 0 | 1 | 1 | 18 | 1 ids | 0 | 0 |

## How far to trust columns 3 to 10

Script: `unverified-basis-audit.py` (`python3 -I unverified-basis-audit.py <repository>`, JSON with every row). It is a static reading, so these are candidates:
- Only citations written as literals or constants count. Checks citing through `ndp_reads()` or a computed list are `undecided`, not clean.
- A literal citation inside a condition counts although the branch may not run.
- Reads hidden in called helpers are not followed, so `read but not cited` is a lower bound. Check ids built from variables are not found (`no builder`).
- Rust tests are matched by the check ids they spell; a test that filters otherwise is missed. EN 1993 reported 6 uncited reads and 5 tests by hand; the script finds fewer there now, partly because its session has worked since.
- A zero in this table is not a proof. Only a Rust run of the outcome rows proves it.

## The fix

- Rule, as data: `verdictOrder` in `🔮️oracles/🥒️steps/🧬️schema/🔣️.json`: fail, warning, unverifiedBasis, pass, info, notApplicable. It is the product's own order (`signature_worst_check`, verification catalogue), so it differs from the order in the task in one point: `pass` ranks above `notApplicable`. An empty family has no verdict (error); an all-idle family is `notApplicable`. Utilisation skips `info` and `notApplicable` members.
- Twins: `check_outcome` (`🐍️.py`), `pick_outcome` (`🦀️.rs`). No TypeScript twin exists.
- Vectors: `🔮️oracles/🥒️steps/🧫️fixtures/👪️family-verdicts/🔣️.json` (8 cases, numpy as third-party reference). Python unit test: 10 pass. Rust tests written, **not compiled**.
- Product: the report summary (`complies`), field and entity feedback, highlight and the verification catalogue were already right. Two places were not: `worst_where` (entity colour and binding) and `EntityEvaluation::worst` took the highest utilisation regardless of status, so an unverified or lower failing row could be painted as pass. Both now rank by `CheckStatus::severity`, then utilisation (`🎬️structural-scene`, not compiled).
- Left alone: the checks window's overall bar shows `Fail` for a report that is only unverified (stricter than true, not a false pass).

## Product code in norm folders with the same pattern (for the sessions)

`max_by` on utilisation without looking at the status, seen by reading; check whether each one colours or judges a group:
- en1990 `🎬️scene/📈️diagrams` `worst_of_column` (also `📉️envelope-and-targets`, `🏗️members`)
- en1993 `🎬️scene/📈️diagrams` `worst` (also `📈️design-diagrams`, `🎬️scene-members/🔩️members`)
- en1999 `🎬️scene/🧰️kit` `worst`, `📈️diagrams` `worst`, `🏗️members`
- en1992, en1996, en1997, en1998, din16798, din18599: further `max_by` hits, mostly over load cases or plots

## Per norm

### en1990

Family rows expecting pass, undecided: `declared-280-mpa en1990.e10.material.beam-B1`, `deviation-10-mm en1990.e11.geometry.beam-B1`, `first-order-alpha-12 en1990.e12.analysis.beam-B1`, `pass-v2-11 en1990.6.11b.beam-B1`, `pass-v2-12 en1990.6.12b.beam-B1`, `pass-v2-24 en1990.e10.material.beam-B1`, `pass-v2-25 en1990.e11.geometry.beam-B1`, `pass-v2-26 en1990.e12.analysis.beam-B1`, `pass-08 en1990.6.11b.beam-B1`, `pass-10 en1990.6.12b.beam-B1`, `pass-rb-12 en1990.6.11b.span-1`, `pass-rb-13 en1990.6.12b.span-1`, `pass-rb-24 en1990.e10.material.span-1`

Rows expecting pass whose check cites an unverified value:
- ⚖️checks::check_reliability_index_for, annex De, cites `ndp.en1990.e90-28.1`: pass-04 `en1990.annex-c.beta`; pass-v2-29 `en1990.annex-c.beta`; pass-rb-31 `en1990.annex-c.beta`
- 📏️serviceability-and-fatigue::deflection_check, annex De, cites `ndp.en1990.e90-24.1`: pass-v2-19 `en1990.a14.deflection.beam-B1`; pass-v2-20 `en1990.a14.deflection-w3.beam-B1`; pass-rb-19 `en1990.a14.deflection.span-1`; pass-rb-20 `en1990.a14.deflection-w3.span-1`; pass-rb-26 `en1990.a14.deflection.span-2`
- 📏️serviceability-and-fatigue::push_sls_vibration, annex De, cites `ndp.en1990.e90-24.2`: pass-v2-21 `en1990.a14.vibration.beam-B1`; pass-rb-21 `en1990.a14.vibration.span-1`
- 📊️annex-analyses::push_reliability_analysis, annex De, cites `ndp.en1990.e90-28.1`: pass-v2-28 `en1990.annex-c.form.rel-1`; pass-rb-30 `en1990.annex-c.form.rel-1`

Rust tests asserting `Pass`:
- `analysis_rows_produce_miner_form_and_annex_d_checks` in `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚖️en1990/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️compliance-report/🦀️.rs`: `en1990.annex-c.form.RA-2`, `en1990.annex-c.form.RA-1`

### en1997

Rows expecting pass whose check cites an unverified value:
- 🏗️project-checks::check_footing_load_cases, annex De, cites `ndp.en1997.gk1.presumptive.clay`, `ndp.en1997.gk1.presumptive.embedment-cap`, `ndp.en1997.gk1.presumptive.embedment-gain`, `ndp.en1997.gk1.presumptive.gravel` (+3 more): pass-02 `en1997.6.5.bearing.footing-F1.lc-bsP`; pass-12 `en1997.6.5.bearing.footing-F1.lc-bsP`; pass-gk1-03 `en1997.6.5.bearing.footing-F1.lc-bsP`; pass-sc-10 `en1997.6.5.bearing.footing-F1.lc-bsP`; pass-sc-16 `en1997.6.5.bearing.footing-F2.lc-bsP`

Read but not cited:
- `📏️sls-pairs::check_sls_pairs` (checks `en1997.6.6.angular.{method}.{}.{}`, `en1997.6.6.pairs.na`, `en1997.6.6.rotation.{method}.{}.{}`): `ndp.en1997.sls.angular-distortion-limit`, `ndp.en1997.sls.tilt-limit`

### en1991

Read but not cited:
- `🧷️wave3-rows::check_support_collision` (checks `en1991.2.collision-height.{}`, `en1991.2.collision-x.{}`, `en1991.2.collision-y.{}`): `ndp.en1991.1-7.impact-height-max`, `ndp.en1991.1-7.impact-height-min`

Rust tests asserting `Pass`:
- `crane_runway_and_silo_geometry_are_checked_with_remedies_and_flagged_unverified_values` in `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏋️en1991/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️completion/🦀️.rs`: `en1991.4.silo-hopper`, `en1991.4.silo-eccentricity`

### en1993

Family rows expecting pass that become `unverifiedBasis` in Rust: `pass-06 en1993.6.3.2.mb`, `pass-07 en1993.7.sls`, `pass-15 en1993.6.3.2.mb`, `pass-18 en1993.6.3.1.nb`, `pass-20 en1993.6.3.3.intb`, `pass-22 en1993.6.3.2.mb`, `pass-24 en1993.6.3.3.intb`, `pass-27 en1993.6.2.3.nt`, `pass-v30-2 en1993.6.2.7.w`

Family rows expecting pass, undecided: `pass-01 en1993.6.2.4.n`, `pass-02 en1993.6.2.5.my`, `pass-03 en1993.6.2.6.vz`, `pass-14 en1993.6.2.5.my`, `pass-19 en1993.6.2.9.mn`, `pass-23 en1993.6.2.9.mn`, `pass-32 en1993.6.2.6.vy`

Read but not cited:
- `🔩️bolt-group-ic-checks::ic_case` (checks `en1993.1-8.3.12.ic.{}`): `ndp.en1993.1-8.3.12.ic.delta-max`, `ndp.en1993.1-8.3.12.ic.lambda`, `ndp.en1993.1-8.3.12.ic.mu`
- `🏷️section-class-checks::check_hybrid_class` (checks `en1993.1-1.5.5.hybrid.{}`): `ndp.en1993.gamma-m0`

Rust tests asserting `Pass`:
- `compliant_example_has_no_fails` in `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/⚖️compliance/🦀️.rs`: `en1993.3-1.tower`, `en1993.6.2.4`, `en1993.1-5.plate`, `en1993.5.comp`, `en1993.6.crane`, `en1993.1-8.3.6.shear`

### en1996

Family rows expecting pass, undecided: `pass-01 en1996.6.1.2.compression.wall-north`, `pass-sc-01 en1996.6.1.2.compression.wall-concentrated`, `pass-sc-05 en1996.6.1.2.compression.wall-slender-ok`, `pass-sc-09 en1996.6.1.2.compression.wall-a`, `pass-sc-13 en1996.6.1.2.compression.wall-b`, `pass-sc-17 en1996.6.1.2.compression.wall-confined`

Rows expecting pass whose check cites an unverified value:
- 🔥️fire-durability-and-reinforcement::check_simplified_and_basement, annex De, cites `ndp.en1996.m07.gamma`, `ndp.en1996.m10.rho2`, `ndp.en1996.m11.limit`, `ndp.en1996.m13.phi1` (+2 more): pass-03 `en1996.3.simplified.wall-north`; pass-sc-04 `en1996.3.simplified.wall-concentrated`; pass-sc-08 `en1996.3.simplified.wall-slender-ok`; pass-sc-12 `en1996.3.simplified.wall-a`; pass-sc-16 `en1996.3.simplified.wall-b`; pass-sc-20 `en1996.3.simplified.wall-confined`
- 🏋️load-case-checks::check_wall_compression, annex De, cites `ndp.en1996.m12.eccentricity-limit`, `ndp.en1996.m12.einit`: pass-08 `en1996.6.1.2.eccentricity.wall-concentrated.ulsinz`; pass-sc-21 `en1996.6.1.2.eccentricity.wall-concentrated.ulsinz`; pass-sc-26 `en1996.6.1.2.eccentricity.wall-concentrated.uls-snow`; pass-sc-31 `en1996.6.1.2.eccentricity.wall-concentrated.seismic`; pass-sc-36 `en1996.6.1.2.eccentricity.wall-slender-ok.ulsinz`; pass-sc-41 `en1996.6.1.2.eccentricity.wall-slender-ok.uls-snow`; pass-sc-46 `en1996.6.1.2.eccentricity.wall-a.ulsinz`; pass-sc-51 `en1996.6.1.2.eccentricity.wall-a.uls-snow`; pass-sc-56 `en1996.6.1.2.eccentricity.wall-b.ulsinz`; pass-sc-61 `en1996.6.1.2.eccentricity.wall-b.uls-snow`; pass-sc-66 `en1996.6.1.2.eccentricity.wall-confined.ulsinz`; pass-sc-71 `en1996.6.1.2.eccentricity.wall-confined.uls-snow`
- 🏋️load-case-checks::check_wall_shear, annex De, cites `ndp.en1996.m01.delta`, `ndp.en1996.m03.fvk0`, `ndp.en1996.m07.gamma`, `ndp.en1996.m20.stability`: pass-09 `en1996.6.2.shear.wall-concentrated.uls-snow`; pass-29 `en1996.6.2.shear.wall-concentrated.seismic`; pass-sc-22 `en1996.6.2.shear.wall-concentrated.ulsinz`; pass-sc-27 `en1996.6.2.shear.wall-concentrated.uls-snow`; pass-sc-32 `en1996.6.2.shear.wall-concentrated.seismic`; pass-sc-37 `en1996.6.2.shear.wall-slender-ok.ulsinz`; pass-sc-42 `en1996.6.2.shear.wall-slender-ok.uls-snow`; pass-sc-47 `en1996.6.2.shear.wall-a.ulsinz`; pass-sc-52 `en1996.6.2.shear.wall-a.uls-snow`; pass-sc-57 `en1996.6.2.shear.wall-b.ulsinz`; pass-sc-62 `en1996.6.2.shear.wall-b.uls-snow`; pass-sc-67 `en1996.6.2.shear.wall-confined.ulsinz`; pass-sc-72 `en1996.6.2.shear.wall-confined.uls-snow`
- 🏋️load-case-checks::check_wall_flexure, annex De, cites `ndp.en1996.m04.fxk`, `ndp.en1996.m07.gamma`: pass-10 `en1996.6.3.flexure.wall-concentrated.uls-snow`; pass-30 `en1996.6.3.flexure.wall-concentrated.seismic`; pass-sc-23 `en1996.6.3.flexure.wall-concentrated.ulsinz`; pass-sc-28 `en1996.6.3.flexure.wall-concentrated.uls-snow`; pass-sc-33 `en1996.6.3.flexure.wall-concentrated.seismic`; pass-sc-38 `en1996.6.3.flexure.wall-slender-ok.ulsinz`; pass-sc-43 `en1996.6.3.flexure.wall-slender-ok.uls-snow`; pass-sc-48 `en1996.6.3.flexure.wall-a.ulsinz`; pass-sc-53 `en1996.6.3.flexure.wall-a.uls-snow`; pass-sc-58 `en1996.6.3.flexure.wall-b.ulsinz`; pass-sc-63 `en1996.6.3.flexure.wall-b.uls-snow`; pass-sc-68 `en1996.6.3.flexure.wall-confined.ulsinz`; pass-sc-73 `en1996.6.3.flexure.wall-confined.uls-snow`
- 🏋️load-case-checks::check_wall_concentrated_load, annex De, cites `ndp.en1996.m14.beta`: pass-12 `en1996.6.1.3.area.wall-concentrated.ulsinz.beam-B`; pass-sc-25 `en1996.6.1.3.area.wall-concentrated.ulsinz.beam-B`; pass-sc-30 `en1996.6.1.3.area.wall-concentrated.uls-snow.beam-C`; pass-sc-35 `en1996.6.1.3.area.wall-concentrated.seismic.beam-B`; pass-sc-40 `en1996.6.1.3.area.wall-slender-ok.ulsinz.beam-B`; pass-sc-45 `en1996.6.1.3.area.wall-slender-ok.uls-snow.beam-C`; pass-sc-50 `en1996.6.1.3.area.wall-a.ulsinz.beam-B`; pass-sc-55 `en1996.6.1.3.area.wall-a.uls-snow.beam-C`; pass-sc-60 `en1996.6.1.3.area.wall-b.ulsinz.beam-B`; pass-sc-65 `en1996.6.1.3.area.wall-b.uls-snow.beam-C`; pass-sc-70 `en1996.6.1.3.area.wall-confined.ulsinz.beam-B`; pass-sc-75 `en1996.6.1.3.area.wall-confined.uls-snow.beam-C`
- 🔥️fire-durability-and-reinforcement::check_fire, annex De, cites `ndp.en1996.m90.fire`: pass-19 `en1996.1-2.fire.wall-a`; pass-sc-76 `en1996.1-2.fire.wall-concentrated`; pass-sc-77 `en1996.1-2.fire.wall-slender-ok`; pass-sc-78 `en1996.1-2.fire.wall-a`; pass-sc-86 `en1996.1-2.fire.wall-b`; pass-sc-88 `en1996.1-2.fire.wall-confined`
- 🪚️detailing::push_chase, annex De, cites `ndp.en1996.chase.t-lower`: pass-20 `en1996.8.6.chase-depth.chase-1`; pass-sc-93 `en1996.8.6.chase-depth.chase-1`; pass-42 `en1996.8.6.chase-depth.chase-1`; pass-43 `en1996.8.6.chase-depth.chase-2`; pass-45 `en1996.8.6.chase-depth.chase-4`; pass-54 `en1996.8.6.chase-width.chase-1`
- 🪚️detailing::push_joints, annex De, cites `ndp.en1996.m52.joints`: pass-22 `en1996.8.5.joint-spacing.wall-a`; pass-sc-85 `en1996.8.5.joint-spacing.wall-a`
- 🔥️fire-durability-and-reinforcement::check_reinforced_masonry, annex De, cites `ndp.en1996.m40.flexure`: pass-27 `en1996.6.6.reinforced.wall-a`; pass-sc-84 `en1996.6.6.reinforced.wall-a`; pass-sc-87 `en1996.6.6.reinforced.wall-b`; pass-sc-92 `en1996.6.6.reinforced.wall-confined`
- 🥞️diaphragm::diaphragm_checks, annex De, cites `ndp.en1996.m95.diaphragm-ratio`: pass-28 `en1996.9.3.diaphragm.x`; pass-sc-95 `en1996.9.3.diaphragm.x`
- 🪚️detailing::push_chase, annex De, cites `ndp.en1996.chase.v.spacing`: pass-46 `en1996.8.6.chase-distance.chase-1`; pass-48 `en1996.8.6.chase-distance.chase-3`; pass-49 `en1996.8.6.chase-distance.chase-4`

### en1999

Rows expecting pass whose check cites an unverified value:
- 🧱️member-checks::member_uls, annex De, cites `ndp.en1999.gamma-m1`, `ndp.en1999.gamma-m2`: pass-02 `en1999.6.1.4.class.purlin-1.flange-top`
- 🥫️thin-wall-checks::sheet_checks, annex De, cites `ndp.en1999.gamma-m1`: pass-38 `en1999.1-4.local.sheet-pass`
- 🔗️connection-checks::welded_checks, annex De, cites `ndp.en1999.gamma-m1`, `ndp.en1999.gamma-m2`, `ndp.en1999.gamma-mw`: pass-108 `en1999.8.6.length.support-weld`

Read but not cited:
- `🔥️fire-fatigue-checks::check_fire` (checks `en1999.1-2.fire.buckling.{}`, `en1999.1-2.fire.field.{}`, `en1999.1-2.fire.ltb.{}`): `ndp.en1999.gamma-m-fi`
- `🔗️connection-checks::pinned_checks` (checks `en1999.8.5.grade.{}`, `en1999.8.5.pin.bearing`, `en1999.8.5.pin.bend`): `ndp.en1999.gamma-m1`, `ndp.en1999.gamma-m2`
- `🥫️thin-wall-checks::shell_checks` (checks `en1999.1-5.buckle`, `en1999.1-5.int`, `en1999.1-5.regime.{}`): `ndp.en1999.gamma-m1`
- `🎯️entity-checks::check_fatigue_category` (checks `en1999.1-3.fat.category.{}`, `en1999.1-3.fat.site-category.{}`, `en1999.1-3.fat.site-location.{}`): `ndp.en1999.gamma-ff`, `ndp.en1999.gamma-mf`

### en1998

Rows expecting pass whose check cites an unverified value:
- 🪧️horizontal-elements::check_overturning, annex De, cites `ndp.en1998.en1.overturning.stabilising-factor`: pass-19 `en1998.1.bldg-office.sys-x.overturning`

## Checks that can report `pass` with today's registry

Counted per check id pattern found in the source. `no unverified citation found` is an upper bound on what can pass, not a proof: citations made through tables or computed lists are not all seen, and informative rows (which never pass) are included. din4108 builds its ids in a way the script hardly sees; din16798, din18599, iso16757 and vdi3805 cite no registry value in what was read.

| norm | check ids | no unverified citation found | blocked in one annex only | blocked in both annexes | undecided |
|---|---|---|---|---|---|
| en1990 | 37 | 20 | 0 | 5 | 12 |
| din18599 | 34 | 34 | 0 | 0 | 0 |
| en1997 | 44 | 23 | 0 | 2 | 19 |
| din16798 | 3 | 3 | 0 | 0 | 0 |
| en1991 | 117 | 78 | 0 | 3 | 36 |
| en1992 | 48 | 46 | 0 | 1 | 1 |
| vdi3805 | 91 | 91 | 0 | 0 | 0 |
| iso16757 | 108 | 108 | 0 | 0 | 0 |
| en1993 | 96 | 28 | 9 | 51 | 8 |
| en1994 | 57 | 42 | 0 | 9 | 6 |
| din4108 | 1 | 1 | 0 | 0 | 0 |
| en1996 | 35 | 11 | 0 | 19 | 5 |
| en1995 | 23 | 21 | 0 | 1 | 1 |
| en1999 | 102 | 50 | 0 | 48 | 4 |
| en1998 | 127 | 73 | 0 | 31 | 23 |

## The 20 unverified values with the most dependent checks

Compare these with the printed standard first. A dependent check is a check id pattern that names the key as a literal or constant, or reads it directly and cites its reads; cells reached through a computed table key are not counted, so table values are understated. One key can unblock a check only if it is the check's last unverified one.

| # | key | norm of the checks | dependent checks |
|---|---|---|---|
| 1 | `ndp.en1999.gamma-m1` | en1999 | 48 |
| 2 | `ndp.en1999.gamma-m2` | en1999 | 30 |
| 3 | `ndp.en1993.gamma-m0` | en1993 | 23 |
| 4 | `ndp.en1993.gamma-m2` | en1993 | 20 |
| 5 | `ndp.en1993.gamma-m1` | en1993 | 18 |
| 6 | `ndp.en1996.m07.gamma` | en1996 | 6 |
| 7 | `ndp.en1999.deflection-ratio` | en1999 | 6 |
| 8 | `ndp.en1998.en5.liquefaction.min-safety-factor` | en1998 | 5 |
| 9 | `ndp.en1994.2.end-plate-bearing` | en1994 | 4 |
| 10 | `ndp.en1994.2.min-transverse-reinforcement` | en1994 | 4 |
| 11 | `ndp.en1994.2.stud-cross-spacing` | en1994 | 4 |
| 12 | `ndp.en1994.2.stud-edge-distance` | en1994 | 4 |
| 13 | `ndp.en1996.m10.rho2` | en1996 | 4 |
| 14 | `ndp.en1992.m-01.gamma-c-persistent` | en1993 | 3 |
| 15 | `ndp.en1996.chase.t-lower` | en1996 | 3 |
| 16 | `ndp.en1996.m12.einit` | en1996 | 3 |
| 17 | `ndp.en1996.m81.phis` | en1996 | 3 |
| 18 | `ndp.en1998.en5.liquefaction.annex-b.csr-factor` | en1998 | 3 |
| 19 | `ndp.en1999.gamma-mw` | en1999 | 3 |
| 20 | `ndp.en1990.e90-28.1` | en1990 | 2 |

## Registry README

The registry counted 4014 entries, 243 verified, 3771 unverified at the time of the audit. The stale counts in `📕️norm/README.md` were removed (English and German) instead of being updated.
