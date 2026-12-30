# Compliance gate (`compliance_gate_all_families`)

No gate rule was changed. All edits are identical in live and `~/norm-frozen`. Live has not been built yet.

## State per plugin

| Plugin | State | Needs live run |
| --- | --- | --- |
| energy | passed in frozen | yes, confirm |
| eurocode-materials | passed in frozen | yes, confirm |
| eurocode-structural | fixed from source, never compiled | yes |
| eurocode | **still fails** (en1990), no change made | no |

Frozen result lines:

- energy: `test compliance_gate_all_families ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.06s`
- eurocode-materials: `test compliance_gate_all_families ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 8.58s`

Paths below are relative to `✏️s/🔌️plugins/📕️norm/🗿️artifacts/`; `S` is `🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema`.

## energy: din18599 had no example with two Fails

Cause: the way the gate loads examples. A residential building has one decidable GEG requirement in this model (H′T; Q_P is deliberately open), and the family's own test `example_assets_decode_and_match_claimed_verdict` asserts that `noncompliant-detached` fails only `din18599.geg.ht-prime`. The shipped example `cooled-office` fails two checks (`din18599.geg.mean-u.1`, `.2`) but was not registered.

Fix: registered `cooled_office` in `🌎️hub/🧩️compositions/📕️norm/🧩️extensions/📒️energy/🧪️tests/🚦️compliance-gate/🦀️.rs`. This adds coverage; no rule changed.

## eurocode: en1990 DE vs EN identical

**Not fixed. The gate rule is too narrow for this family.**

- The rule compares limit and computed only of check ids present under both annexes, on the default document (a CC2/RC2 office building).
- The annexes differ for that document in *which checks exist*: `ultimate_equations` (`⚖️en1990/S/💡️inferences/🏗️ultimate-limit-state/🦀️.rs`) offers Eq. 6.10 under NA-DE and Eq. 6.10a/6.10b under EN, so the differing results have different ids and are never compared.
- The registry values of `ndp.en1990.*` that differ between the annexes are only `kfi.1` (RC1), `psi.footbridge_service.1`, `psi.temperature_bridge.0` and `a1.override.{gamma,xi}.allowed`. None applies to an RC2 building without overrides, so shared ids are correctly identical.

Passing it would need a contrived default (CC1/RC1 office or an override row). Suggested rule for the owner to decide: also count a difference in the set of check ids as divergence.

## eurocode-materials

en1996 (verified by the frozen gate):

- `lintel-load`, `q-min`, `q-max`: text had no words or German variant; added both (`🪨️en1996/S/📇️masonry-catalogue/🧱️vertical-load/🦀️.rs`, `🌦️serviceability-simplified-and-fire/🦀️.rs`).
- `6.1.2.eccentricity`: with both eccentricities over the limit only one was offered. Now a joint remedy writes both (`🪨️en1996/S/⚖️masonry/🧱️evaluate-wall/🏋️load-case-checks/🦀️.rs`).

en1999 (verified by the frozen gate), all remedy computation, under `🪶️en1999/S/💡️inferences/⚖️checks/`:

- `6.2.8.mv`: the load factor came from the governing combination only; another combination with a larger moment stayed failing. `worst_by_id` now keeps the smallest at-most value of every failing combination (`📏️parts/🦀️.rs`).
- `6.3.3.int`: loads were scaled by 1/u although the interaction exponents are below 1. The factor is now found on the interaction itself and written jointly (`🧱️member-checks/🦀️.rs`, `🌀️free-outline-stability/🦀️.rs`; `jointly`, `load_factor` made public).
- `1-2.fire`, `1-2.fire.ltb`: at 944 °C the resistance is zero, so shortening the duration to 0 s could not clear (start temperature 320 °C). A joint remedy now starts at 20 °C, shortens the duration to the target temperature and lowers the fire-situation loads by the utilisation at that temperature (`🔥️fire-fatigue-checks/🦀️.rs`). The result is honest but small: this unprotected section has only a very short fire duration and a fraction of the loads.

## eurocode-structural (not compiled)

- en1992 `1-2.a`: the remedy raised only `fire.axisDistance`, but the placed bars then govern. Now `axisDistance` and `cover` are written jointly; the cover is the smallest millimetre step for which `placed_axis_distance` of the rebuilt section reaches a_req. Bars with explicit positions keep the advisory (`🏛️en1992/S/💡️inferences/⚖️checks/📋️members/🔥️fire-anchorage-bridge-and-liquid-checks/🦀️.rs`).
  Hand check, `beam-B1`: cover 15 + link 6 + φ/2 6 = 27 mm, corner rule −10 mm = 17 mm (as reported). For a_req = 55 mm: cover 53 mm.
- en1994 `7.4.crack`: neither reinforcement nor spacing alone clears (s = 350 mm > 300 mm, A_s 80 mm²/m below minimum) and the fallback asked for 0.05 m²/m only. Now a joint remedy: the largest 25 mm spacing step that is feasible (275 mm expected), then the smallest reinforcement at it (`🧩️en1994/S/💡️inferences/🧮️compliance/🏗️beams/🦀️.rs`).

## Not verified

- Live build and live gate runs.
- en1992 and en1994 fixes: not compiled.
- Family model tests after the fixes: en1999 (first try found a compile error, fixed; never ran), en1992, en1994, din18599.
- en1996 model tests ran in frozen with 2 failures in assertions unrelated to the edited lines, not re-run without the edits: `compliance_tests::one_action_of_zero_beside_others_is_named_without_changing_the_status` (expects `qKSnowPa = 0`, text says `Snow load q_k = 0`) and `cases::tests::a_design_case_with_a_number_outside_its_range_names_the_input_and_calculates_nothing` (m-20 input). The third target passed 13 tests.

## Scripts in this folder

`gate-fix.py <root>` (the edits, idempotent), `gate-diag.rs` (per-check remedy printout), `gate-run.sh`, `frozen-artifact-test.sh`.
