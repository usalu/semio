# 🫨️ EN 1998: schema change for the build pause

Prepared 23 December, last change 06:40. **Nothing of it is applied; all of it is now finished as patches.** None of the Rust has been compiled. It follows the coordinator's two decisions of 22 December. The interim rules are live (see `norm-en1998-2026-12-22.md`).

## New fields

| Row | Field | Type, neutral value | Meaning |
|---|---|---|---|
| `assessments[]` | `retrofitChordRotationYieldRad` | number ≥ 0, 0 | θ_y after the retrofit |
| `assessments[]` | `retrofitChordRotationUltimateRad` | number ≥ 0, 0 | θ_um after the retrofit |
| `assessments[]` | `retrofitCapacitySource` | text, empty | source of the two values: test report, approval, calculation |
| `buildings[]` | `analysisMethod` | the existing `AnalysisMethodChoice` (`derived`, `lf`, `mrs`, `pushover`, `nlth`), `derived` | method behind the seismic action effects |
| `buildings[]` | `structuralModel` | `planar`, `spatial`, `unstated`; `unstated` (`unspecified` is reserved for the zero value in protobuf) | model behind the seismic action effects |
| document | `statedZeros[]` | list of `path` and `reason`; left out when empty | a 0 that is meant, with its source; for EN 1998 `site.sApR` (German annex) and `site.aGr` (other annexes) |

Labels that gain "(0 = none)" in both languages, in the same step (coordinator, 23 December). No value and no rule changes:

| Field | English | German |
|---|---|---|
| `buildings[].setbackRatio` | Largest set-back as share of the plan dimension below (0 = none) | Größter Rücksprung als Anteil der darunterliegenden Grundrissabmessung (0 = keine) |
| `buildings[].planEnvelopeGapRatio` | Area between plan outline and convex envelope per floor area (0 = none) | Fläche zwischen Grundriss und konvexer Hülle je Geschossfläche (0 = keine) |
| `bearings[].offsetDisplacementM` | Offset displacement of the bearing (permanent and half the thermal share) (0 = none) | Vorverschiebung des Lagers (ständiger und halber thermischer Anteil) (0 = keine) |
| `isolationSystems[].offsetDisplacementM` | Offset displacement (permanent and half the thermal share) (0 = none) | Vorverschiebung (ständiger und halber thermischer Anteil) (0 = keine) |
| `bridges[].bearingOffsetDisplacementM` | Bearing offset displacement (permanent and half the thermal share) (0 = none) | Vorverschiebung der Lager (ständiger und halber thermischer Anteil) (0 = keine) |

The factor 0.8 on q for buildings irregular in elevation becomes a registry row, cited by the base shear and by `regularity.claim`. No source for the value was found; it stays unverified.

## Rules after the change

1. **Chord rotation.** A capacity after retrofit with a source replaces the smaller-value rule; it is divided by CF and γ_el like an entered one. Result at best `unverifiedBasis`, because the program cannot check the source. Without a source it does not count, and the remedy points to `retrofitCapacitySource`. The remedy of a failing check then names the new field instead of the demand.
2. **Regularity.** `regularity.claim` fails when a building irregular in elevation declares `lf`, or one irregular in plan declares `planar`. With `mrs`, `pushover` or `nlth`, and `spatial` where needed, it does not fail; while the factor 0.8 has no source it is `unverifiedBasis`. `derived` or `unstated` stays `unverifiedBasis`, as now.
3. `lfm` fails when `lf` is declared and not applicable. `torsion` no longer fails for an irregular plan with a declared spatial model.
4. **Zone 0** (coordinator, 23 December), with the shared list `statedZeros` instead of `zoneZero` and `zoneZeroSource`:

| Entry that counts for the annex | Statement | `zone0` rows of the site and every building |
|---|---|---|
| 0 | with a reason | `notApplicable`, the row quotes the reason |
| 0 | none, without a reason, or only for the other annex's entry | `unverifiedBasis`, as live now |
| above 0 | any | no `zone0` row; `en1998.statedZero.<n>` fails |

`en1998.site.aGr.derived` fails when `sApR` is stated as 0 while `aGr` is above 0. Without such a statement it stays a warning. `En1998Snapshot::low_seismicity()` and the outcome document `families-zone0` get the statement.

## Modal analysis: decided and prepared

The coordinator decided on 23 December that the program computes the modal forces itself. `en1998-modal.patch` does this for a building with `analysisMethod = mrs`: storey masses, effective storey stiffnesses, the design spectrum with the reduced q, SRSS or CQC. Storey forces, storey shears and base moment are each combined over the modes. All modes take part; the new row `modalMass` compares their mass with 90 %. A storey without the needed stiffness leaves every row that depends on the forces open (`unverifiedBasis`), with a remedy that names the field; the lateral force method never stands in. That covers base shear, modal mass, storey shears, P-Δ, overturning, diaphragms, component combination, foundation bearing and sliding, and the part 3 capacity. A missing storey load still fails `baseShear`, as today.

It replaces the lateral force method in base shear, storey shears, P-Δ, overturning, diaphragms, component combination, foundations, the assessment demand of part 3 and the drawings.

What it does not do: the model is planar with one degree of freedom per storey, so torsion still comes from the factor δ. Entered drifts stay as entered. The upper limit of the foundation overstrength still uses the spectrum ratio at T1. A building irregular in plan stays `unverifiedBasis` until a spatial result can be entered.

## Order in the build pause

1. Green Rust tests for the present state.
2. Registry, after asking for the slot: `en1998-registry-rows.py --write`, then the generator. Two new rows, both unverified: `en1.q.elevation-irregularity` (0.8) and `en1.modal.independent-period-ratio` (0.9). The 90 % row exists already.
3. In the subset folder `✳️any`: `patch -p1 < en1998-q-factor.patch`. Without the rows of step 2 the program stops with an unknown registry id.
4. From the repository root: `en1998-schema-fields.patch`. After `en1999-weld`, because both add rows to the same shared lists.
5. In the same folder: `patch -p1 < en1998-modal.patch`. It needs `buildings[].analysisMethod` and does not compile without it.
6. After `stated-zeros` and `number-classes`, from the repository root: `en1998-rules.patch` (rules 1 to 3), then `stated-zeros-en1998.patch` (rule 4).
7. One outcome document with `mrs`, so that the row `modalMass` exists for trace item SEI-42, and the rows of an irregular building.

Checked so far: both patches apply together to the live files. The kernel, compiled on its own, agrees with an independent scipy solution in five cases (worst deviation 1.3e-12; four SRSS, one CQC). The patched Python oracle leaves all 8,186 rows of 35 documents unchanged while no building declares `mrs`. **Not checked: the changed checks and drawings have not been compiled.**

## Files

| Patch | Size | Touches outside EN 1998 |
|---|---|---|
| `en1998-schema-fields.patch` | 1092 files | mutation leaf taxonomies v1 and v2, `payload-bindings` count, schema document index |
| `en1998-rules.patch` | 19 files, with the factor 1.2 for plans with an offset and the torsion row as information | nothing |
| `stated-zeros-en1998.patch` | 96 files | mutation leaf taxonomies v1 and v2, schema document index |

New mutations: tags 380 to 384 for the fields, 385 `change-stated-zero`, 386 `remove-stated-zero`. The scripts that write the patches are in `en1998-pause-tools`. If the live EN 1998 folder changes, they have to be written again.

## Tests first

0. Zone 0: five outcome documents (not stated, no reason, other annex, and two contradictions), plus the stated one.
1. Retrofit value with source raises the capacity; without source it changes nothing.
2. The four combinations of regular and irregular, each with an allowed and a forbidden method.
3. The Python oracle gets both rules, and outcome rows for one retrofitted member and one irregular building with modal analysis.
