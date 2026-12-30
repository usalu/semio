# EN 1991: registry values and `pass` verdicts, 2026-12-22

Follow-up to the EN 1991 part of `unverified-basis-audit-2026-12-22.md`. Findings about Rust are read from the source; nothing here has been compiled or run in Rust. All 672 EN 1991 registry entries are `unverified`, so every verdict that rests on one must be `unverifiedBasis`, or `fail`.

## `check_support_collision`: no change needed

The audit reports `impact-height-min` and `impact-height-max` as read but not cited. They are cited: the reads are logged by `ndp_common`, and `info_check` (`🚂rail-silo/🦀️.rs:46`) ends in `.ndp_reads()`. `covers` in the same file does the same for `collision-x` and `collision-y`. The oracle already expects `unverifiedBasis` for the three. The audit script does not follow the helper.

## The 16 undecided rows

| rows | check | rests on a registry value | outcome |
|---|---|---|---|
| pass-v2-43, pass-v2-44 | `dyn-cscd` | yes, terrain and `k-r` values | changed to `unverifiedBasis`; the product already cites |
| pass-v30-7 | `derailment-force` | cites `derailment-table` | changed, as above |
| pass-v30-8 | `helicopter-force` | `helicopter-c` | changed, as above |
| pass-v30-9 | `tie-force` | `tie-internal`, `tie-cap` | changed, as above |
| pass-v2-11 | `wind` | yes, wind profile and `vb0` | wrong `pass`, needs the Rust change below |
| pass-v2-47 | `gas-temperature`, parametric | yes, through the design fire load | needs the Rust change |
| pass-v30-104, pass-v30-105 | `validity` | yes, through q_t,d | needs the Rust change |
| pass-v30-52 | `bridge-wind-reaction` | yes, through F_W,x | needs the Rust change |
| pass-v2-18 | `gas-temperature`, nominal | no | `pass` is right |
| pass-v2-50 | `opening-factor` | no, geometry only | `pass` is right, but the product probably reports `unverifiedBasis`: the check collects the reads of the fire load computed before it |
| pass-v30-55, pass-v30-58 | `dyn-frequency`, `impact-energy` | no | `pass` is right |
| pass-v30-69, pass-v30-98 | `roof-surface-extent`, `stage-load` | no | `pass` is right |

Also changed, outside the 16: pass-v30-4 `stage-combination`, which cites `combination-psi0`.

Oracle: `🔮️oracles/🚦️check-outcome/🐍️.py` now sets these statuses through `registry_status` (a fail stays a fail). No utilisation changed. Self-check passes; all 235 rows of the feature agree with the oracle.

## The underlying fault

`discard_ndp_reads` states the rule: a verdict cites exactly the parameters it rests on. Two things break it.

1. `assess_covers` (`⚖️checks/🧱️parts/🦀️.rs:104`) and `deviation` (`🌪️wave3-checks/🦀️.rs`) cite nothing, even when their required value was read from the registry. The reads stay in the log and can be cited by the next check instead.
2. Where two values are computed before two checks, the first check takes all citations and the second passes: `hoist-test-dynamic`, `footbridge-horizontal`, `rail-group-udl` and others.

The Python oracle copies this behaviour on purpose (`pending` in `collection_rows` and in `Emit`), so product and oracle agree on a wrong `pass` and no test can notice.

Checks outside the 16 rows that rest on registry values and expect `pass` today, from reading: `self-weight`, `snow`, `partitions`, `h-net`, `thermal`, `impact`, `snow-guard`, `lm1-tandem`, `lm1-udl`, `lm1-lane`, `lm1-lane-udl`, `lm1-remaining`, `lm2`, `silo-patch`, `lm3-vehicle-lateral`, `lm3-vehicle-position`, `hoist-test-dynamic`, `footbridge-horizontal`, `rail-group-udl`. The list may be incomplete.

## The change (written, not yet compiled)

The sections above describe the state before this change.

- `assess_covers` and `assess_covers_on` cite every registry value read since the previous check; `assess_covers_on` and the new `info_check_on` also take ids of values computed earlier. The two private `covers` helpers did the same and are gone.
- Values used by several checks are recorded once and handed on: ground snow load, basic wind velocity, pressure coefficients (c_pe,10 and c_pe,1), design fire load, LM1 tandem, UDL and LM2 axle (also for the load group), special vehicle length and width, bridge wind force, impact force, thermal gradients.
- Where two values were computed before two checks, each is now computed right before its own check: hoist test loads, footbridge horizontal force, lane tandem and lane UDL.
- `opening-factor` no longer picks up the reads of the fire load and stays `pass`.
- Same value, same citation: the rail load group axle and UDL cite `ndp.en1991.e2-14.1` like the LM71 checks, the crane runway reaction cites `ndp.en1991.e3-01.4` like the wheel load.
- `design_fire_load_j_m2` read the occupancy table even for a user-specified load, only to obtain a factor that is always 1. The read is removed, the result is unchanged.

Consequence: a near-limit or non-governing `Warning` on an unverified value now shows as `unverifiedBasis`, because `build()` ranks it higher. This affects the partition allowance in the example and `group.selected`.

Hand-changed tests and fixtures:
- check-outcome feature: 34 further rows, status only.
- oracles `🚦️check-outcome` and `🌪️hazard-families`: `pending` removed, each row states whether it rests on a registry value; three self-check assertions follow.
- `🔬️completion`: `impact.multi.0` is `UnverifiedBasis`; the warning test uses the concentrated load, which rests on no registry entry; new test `a_verdict_cites_the_registry_values_it_rests_on_whatever_check_ran_before_it`.

## Tables written directly in Rust

Rule: a verdict that rests on a number from a standard needs a registry entry; pure geometry and mechanics do not. `en1991-registry-tables.py` completed 6 entries, added 13 and removed `1-7.tie-cap` (now `1-7.tie-min`); written on 22 December, tables generated, dry run clean over 4038 rows. All stay `unverified`.

Five entries are own assumptions (`ownAssumption`): `1-7.mills-blast`, `1-1.c3-choice`, `1-1.density-choice`, `4.a-k`, `4.a-mu`. The choices have entries of their own, so the tables around them stay norm values: imposed loads cite `c3-choice` only for C3 with EN values, self-weight cites `density-choice` only for a material with a range. `e17.blast` now holds only the Annex D gas formulas.

| Entry | Holds | Cited by |
|---|---|---|
| `e11.na-table` | Tables 6.2 (EN) and 6.1DE (DE), q_k/Q_k | imposed, floor-force, concentrated |
| `e11.density` | densities of Annex A | self-weight |
| `1-6.construction-load` (new) | load by activity | construction, stage-load |
| `2.notional-lanes` (new) | Table 4.1 | lane-width; notional-lanes when no lanes are entered |
| `2.footway-q`, `2.footway-gr1a-q`, `2.lm3-axle`, `2.lm4-q` (new) | one number each, read by the code | footway, lm3, lm4, group.selected |
| `2.rail-dynamic-factor` (new) | factors of 6.4.5.2 | rail-dynamic |
| `4.a-mu`, `4.a-k` (new) | 1.15 and 1.2, read by the code | silo pressure, patch, wall friction, discharge |
| `e12.firecurves` | nominal curves | gas-temperature, h-net (nominal) |
| `e12.annex-c` | flame and plume constants | local-flame, local-plume |
| `e14.annex-b` | n_1 = 46/h | dyn-frequency when no frequency is entered |
| `1-7.mills-blast` (new) | Mills blast fit | explosion |
| `e17.blast` | gas explosion, Annex D | gas-explosion |

Not certain, and said so in the entries. None of the values was compared with a print; "spec" is `en1990-en1991-target.md`:
- Construction loads: spec supports only personnel 1.0 and storage 0.2 (as a minimum). Machinery and concreting 3.0, scaffolding and formwork 1.0 have no source.
- Densities: hardwood, natural stone, plaster and soil fill have no source; asphalt is 24 in the spec and 23 in the code.
- Imposed loads: EN C3 uses 4.0 of the range 3.0 to 5.0; DE A2 uses Q_k = 1.0, for which the spec gives nothing.
- Footway: the spec has 5 kN/m² only for load group gr3; the clause is not certain.
- LM3: the DE value is not known.
- Silo factors: the spec has question marks, and the factor depends on the bulk solid.
- Blast fit: no clause of EN 1991-1-7 is known that contains it.

20 more check-outcome rows changed from `pass` to `unverifiedBasis`, 60 in total; no utilisation changed, all 235 rows agree with the oracle (Python only). New test `registry_tables_hold_exactly_the_values_the_checks_use` compares the three text tables with the values in the code. Two tests expect `UnverifiedBasis` instead of `Pass` (nominal gas temperature, stage-load.long); the near-limit warning is now tested on the tank, which rests on no registry entry.

Rows still `pass`: opening-factor, machine-force, falling-load, execution-imperfection, lane-inside, notional-lanes with entered lanes, crane-position, silo-hydraulic-radius, dyn-frequency with an entered frequency, impact-energy, roof-surface-extent.
