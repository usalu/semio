# Acceptance expectations against today and after the pause (23 December, about 11:35)

**Today** is the live tree: the norms' outcome tables and Python oracles; contract tests of the feature table and the time-travel witness 14 pass, 0 fail (run `20261223T103452849Z-88653-gba24a`); time-travel oracle 15 of 15 rows without a problem. **After the pause** is the end state of the 96 rehearsed steps (`scratchpad/end/tree`, restored by me after my own damage): the same oracles and tables run there. Nothing was run in Rust or in a browser.

## Feature rows (`features.json`) and time-travel witness

| Norm | Expectation | Today | After the pause | Who changes it |
|---|---|---|---|---|
| din4108 | feature, `demo`: after the edit `din4108-2.frsi.wall-north` fail 104.2 % | holds | holds | nobody |
| din4108 | time travel, `failing-thin-insulation`: `din4108-bb2.delta-u` 100.0 % then 50.0 % | holds | holds | nobody |
| din16798 | feature, `compliant-office`: after the edit `din16798-1.vent.zone-office` fail 110.0 % | holds | holds | nobody |
| din16798 | time travel, `compliant-office`: `din16798-1.noise.zone-office` 97.1 % then 70.0 % | holds | holds | nobody |
| din18599 | feature, `demo`: after the edit `din18599.geg.ht-prime` fail 104.9 % | holds | holds | nobody |
| din18599 | time travel, `compliant-two-zone`: `din18599.geg.ht-prime` 69.8 % then 94.0 % | holds | holds | nobody |
| en1990 | feature, `accidental-seismic-compliant`: after the edit `en1990.str.beam-B1.6.10` fail 109.6 % | holds | holds | nobody |
| en1990 | time travel, `road-bridge-compliant`: `en1990.a2.acceleration.deck-D1.sls-D1` 40.0 % then 80.0 % | holds | holds | nobody |
| en1991 | feature, `multi-fail-noncompliant`: after the edit `en1991.1-1.imposed.office-l1` open 36.1 % | holds | holds | nobody |
| en1991 | time travel, `de-office-compliant`: `en1991.1-1.self-weight.slab-rc` 83.3 % then 91.7 % | holds | holds | nobody |
| en1992 | feature, `liquid-retaining-fem-anchor`: after the edit `en1992.7.3.crack.wall-W1` open 50.3 % | holds | holds | nobody |
| en1992 | time travel, `compliant-prestressed-beam`: `en1992.7.4.ld.beam-PS1` 90.6 % then 68.0 % | holds | holds | nobody |
| en1993 | feature, `high-strength-connection`: after the edit `en1993.6.3.1.nb` fail 216.6 % | holds | holds | nobody |
| en1993 | time travel, `heb240-compliant`: `en1993.7.sls.sls-char-q-imposed` 30.3 % then 60.6 % | holds | holds | nobody |
| en1994 | feature, `composite-floor-beam`: after the edit `en1994.7.3.1.deflection.beam-B1` open 65.5 % | holds | holds | nobody |
| en1994 | time travel, `composite-floor-beam`: `en1994.7.4.crack.beam-B1` 69.2 % then 80.0 % | holds | holds | nobody |
| en1995 | feature, `glulam-floor-beam`: after the edit `en1995.8.spacing.a3t.conn-C1` fail 116.7 % | holds | holds | nobody |
| en1995 | time travel, `glulam-floor-beam`: `en1995.7.3.velocity.beam-B1` 0.5 % then 14.3 % | holds | holds | nobody |
| en1996 | feature, `loadbearing-wall`: after the edit `en1996.3.simplified.wall-north` open 5.2 % | holds | holds | nobody |
| en1996 | time travel, `loadbearing-wall`: `en1996.2.bedjoint.wall-north` 80.0 % then 90.0 % | holds | holds | nobody |
| en1997 | feature, `compliant`: after the edit `en1997.11.bishop.slope-S1` fail 115.2 % | holds | holds | nobody |
| en1997 | time travel, `compliant`: `en1997.10.hyd.upl-U1` 66.7 % then 33.3 % | holds | holds | nobody |
| en1998 | feature, `seismic-multipart`: after the edit `en1998.4.si-1.wall` fail 114.5 % | holds | holds | nobody |
| en1998 | time travel, `seismic-rc-frame`: `en1998.1.bldg-office.capacityDesign.joint.joint-1` 57.8 % then 86.7 % | holds | holds | nobody |
| en1999 | feature, `aluminium-roof-purlin`: after the edit `en1999.7.2.defl.purlin-1` fail 133.1 % | holds | **open** 133.1 %, not fail (deflection limit is an own assumption; EN 1999 weld step) | step after `reads-en1999`: `features-en1999-after-weld.patch` (coordinator adds it; EN 1999 session told) |
| en1999 | time travel, `aluminium-roof-purlin`: `en1999.1-3.fat.range.fat-1` 84.8 % then 60.6 % | holds | holds | nobody |
| iso16757 | feature, `demo`: after the edit `iso16757.5.8.scriptLimits.capacity` open 0.0 % | holds since 11:23 (ISO 16757 session changed it: open instead of fail) | holds | done by ISO 16757 |
| iso16757 | time travel, `demo`: `iso16757.5.8.scriptLimits.recursion` no ratio then 0.0 % | values hold by the oracle; **to confirm**: the witness wants no percentage before the edit, but the Checks row of an information result prints `0 %` | holds | ISO 16757 session (asked) |
| vdi3805 | feature, `demo`: after the edit `vdi3805.2.curve.kvsMatch.VLV-50-001.curve-kvs` open 190.0 % | holds | holds | nobody |
| vdi3805 | time travel, `blatt-6`: `vdi3805.6.n.RAD-600` 86.7 % then 93.3 % | holds | holds | nobody |

No time-travel row pins a status, only the percentage.

## Route table (`🔣️.json`) and the single route tests

| Norm | Expectation | Today | After the pause | Who changes it |
|---|---|---|---|---|
| 15 routes | route table: loads, draws, picker, example receipts, no faults, pane, locale | no check result is pinned | same | nobody |
| en1992 | remedy: example `failing-under-reinforced`, `en1992-4.interaction.anc-1` fails, after Apply at most 100 % and pass, warning or open | fails (1468 %) by the oracle; the state after Apply needs the app | fails (1468 %); interaction exponents then come from the registry | nobody |
| din4108 | the catalogue selects `din4108-2.table3.wall-north` by its title (`🟦️overview.ts`) | title present | title present, no status pinned | nobody |
| din16798 | `din16798-7.infiltration` and `steady-pressure.reference` show open; three computed volumes and speeds (`🟦️envelope-airflow.ts`) | holds by reading the source | infiltration still open; the files that compute the three values are unchanged | nobody |
| din18599 | computed values of daylight, room index and wind months; trace rows DE-28 and DE-36 (`🟦️facade-daylight.ts`, `🟦️wind.ts`, `🟦️overview.ts`) | not re-run | trace rows unchanged; wind and room-index computation unchanged; `lighting-water-cooling-checks` changes only which zeros count; computed values not re-checked (no oracle without the app) | nobody expected |

## Which edit makes a check fail

After the pause the feature edit ends in **fail** for din4108, din16798, din18599, en1990, en1993, en1995, en1997 and en1998, and in **open** for en1991, en1992, en1994, en1996, en1999, iso16757 and vdi3805.

## Limits of this comparison

- din4108 and din16798 have no evaluating outcome oracle I could call; their two feature rows were compared with the outcome tables only.
- The single route tests were compared by reading which source files differ, not by running them.
- A patch added to the pause after about 11:25 is not in the end state. Run `acceptance-expectations.py <tree>` on a new end state to repeat the feature and witness part.
