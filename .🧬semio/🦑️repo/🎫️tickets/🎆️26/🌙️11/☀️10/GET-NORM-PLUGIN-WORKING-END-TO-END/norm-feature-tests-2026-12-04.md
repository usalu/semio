# Norm Feature Tests 2026-12-04

Run host: `repo test-file <🥒️.feature>` (repo-case runner: Rust adapter + independent Python oracle per triad).

| Standard | Test | Verdict | Fix |
| --- | --- | --- | --- |
| DIN V 18599 | mutate-din18599-1 | contract FAIL: 58 duplicated Examples rows (170 breaches) | fixed: deduplicated the id rows of both outlines |
| DIN 4108 | cross-checks | contract FAIL: no adapter, no id cells, unknown oracle id | open |
| DIN 16798 | cross-checks | contract FAIL: same | open |
| DIN V 18599 | cross-checks | contract FAIL: same | open |
| ISO 16757 | cross-checks | contract FAIL: same | open |
| VDI 3805 | cross-checks | contract FAIL: same | open |
| DIN 16798 | indoor-comfort | contract FAIL: no adapter() in 🐍️.py, no id cells, unknown oracle id | open |
| DIN 4108 / 16798 / 18599 / VDI 3805 | scene-<std>-1 | contract FAIL: feature declares no scenarios, no adapter | open |
| DIN 4108 | mutate-din4108-1 (oracle role, exhaustive) | PASS 123/123 | none needed |
| DIN 16798 | mutate-din16798-1 (oracle role, exhaustive) | PASS 113/113 | none needed |
| DIN V 18599 | mutate-din18599-1 (oracle role, exhaustive) | was FAIL 144/145: `change-zone-thermal-mass` after-snapshot changed `lightingPowerWM2` 6.0 to 7.5 although the mutation and the committed diff only touch `thermalMassClass` and `cWirkWhM2k` | fixture repaired (after.json keeps 6.0); now PASS 145/145 |
| ISO 16757 | mutate-iso16757-1 (oracle role, exhaustive) | was FAIL 27/67 (16 errored, 11 failed): oracle engine did not read `index: null` as append, mapped inverse partners only for `insert-`/`remove-` (not `introduce`/`retire`/`add`), applied only the declared field of a set-field kind (`change-script-limits` declares `scriptLimits.timeoutMs` but writes three fields) and did not know map upserts (`change-part-number-input {key,newValue}`) | engine fixes in `🔮️oracles/🏃️execution` (see files); now PASS 67/67 |
| VDI 3805 | mutate-vdi3805-1 (oracle role, exhaustive) | was FAIL 34/42: derived `index.entries` was not discovered when a product value is spelled twice, map upsert `change-edition-profile {sheet,newChoice}` restored the wrong slot, inverse of `remove-product` had no `add-product` partner, `change-product-configuration` did not carry the mirroring 210 record | engine fixes + VDI `settle` (210 valve record, VDI 3805 sheet 2); now PASS 42/42 |
| EN 1991 | check-outcome-en1991-1 (oracle role) | was FAIL 228/235: floor imposed-load utilisation expected 0.6/1.8/0.55/1.3, but EN 1991-1-1 6.3.1.2(10) with the DE NA Eq. 6.1a (alpha_A = 0.5 + 10/A = 0.5417 at 240 m2) gives 0.3611/1.0833; production and oracle agree, the fixtures were stale (alpha_n 0.9 era) | rows pass-01/fail-03/fail-04 updated; `actions-all-pass`/`actions-all-fail` `office-l1.assumedQk` rescaled so the designed 0.55/1.3 hold again |
| EN 1990, EN 1991 (round-trip, oracle-comparison, catalogue, mutate, rail) | oracle role | PASS | none |
| Plugin legacy cases | `🧪️tests/*` (9, TS), `⚖️compliance/🧪️tests/*` (14, Python), scene-* (15), cross-checks (5), indoor-comfort | contract FAIL: no @oracle/@comparison tags or unregistered ids, no adapter(), no scenarios | open, not converted |
| All Rust subject roles | exhaustive mutate etc. | not verified: local cargo builds are cancelled by the host warden (memory) and fleet has no idle machine | retry queue in `run-rust-queue.sh` |
| framework | `repo test-file` budgets | `.rs` cargo routes already had a separate preparation (compile) ceiling (`native.cargo.maximumFundedMs`, 2 h) next to the 900 s running budget, but `.feature` case routes ran the cold cargo build of the Rust subject inside the 900 s | case routes now carry the same preparation allowance: `🔬️test-file/🟦️.ts` (route builder) and `🔬️test-file/🏃️run/🟦️.ts` (total timer and child limit); not exercised yet, no test run done |
| EN 1990 | rail-and-overrides 15/15, check-outcome 141/141, catalogue 63/63, mutate 286/286, round-trip 3/3, oracle-comparison 5/5 (oracle role) | PASS | none |
| EN 1991 | mutate 649/649, round-trip 3/3, oracle-comparison 11/11 (oracle role) | PASS | none |
| EN 1992 | mutate 328/328, round-trip 4/4 (oracle role, after the engine edits) | PASS | none |
| EN 1992 | en1992-catalogue (oracle role) | was FAIL 55/72 (14 failed, 3 errored): 13 rows expected MPa/mm/N·mm while Rust `Outcome` and the oracle both carry SI; oracle had no `T-01` handler; `D-02` answers `fck_min@cap` | rows converted to SI in the feature, `T-01` handler (t_ef = max(A/u, 2(c + phi_l/2))) added to `🔮️oracles/⚖️compliance/🐍️.py`, `@cap` mapped in the catalogue adapter; rerun pending, D-02 vs Rust `value()` (provided 30 vs required 25) unverified |
| EN 1993 | round-trip 4/4, storey 6/6, oracle-comparison 6/6 (oracle role) | PASS | none |
| EN 1993 | section-class and later cases, EN 1994 to EN 1999 | not yet run or result lost (another agent deleted the generated folder) | rerun pending |

## Hand-off 2026-12-05 03:50 (sweep stopped, own processes only)

Stopped by exact pid: `run-sequential.sh`, `run-oracle-all2.sh` and its queued case run. No run of mine is alive.

Results above are the only verdicts obtained. Unrun or without a verdict:

| Standard | Item | State |
| --- | --- | --- |
| EN 1991 | catalogue (oracle role) | no verdict, died twice on `ResourceLoanDeadlineExhausted` while queued in the scheduler (queue wait counts against the invocation deadline) |
| EN 1991 | check-outcome (oracle role) | fixtures corrected (stale alpha_n era values, alpha_A per DE NA Eq. 6.1a), rerun not done |
| EN 1992 | oracle-comparison, check-outcome (oracle role) | no verdict |
| EN 1992 | catalogue (oracle role) | 55/72 before the fixes (SI units in 13 rows, `T-01` oracle handler, `@cap` mapping); rerun not done; D-02 rows may still fail against Rust `value()` (provided 30 vs required 25) |
| EN 1993 | section-class, mutate, special-parts, frame-eigen, clauses, vid-checks, stress-range style cases | no verdict (round-trip, storey, oracle-comparison passed) |
| EN 1994, 1995, 1996, 1997, 1998, 1999 | every case, oracle role | not run |
| all 15 standards | Rust subject role (mutate, check-outcome, round-trip, catalogue, oracle-comparison) | not verified; no cargo build of mine completed (warden cancellations, scheduler queue, an unresolved OS-plugin module for a while, then a din4108 run killed by another agent) |
| DIN 4108, 16798, 18599, ISO 16757, VDI 3805 | `subjectHostPackages` in `🔮️oracles/🔣️.json` | not added; the adapters use `_mutations`, `_io` and `_model` crates the oracle registrations do not list; needs one real cargo build to confirm |
| EN 1999 | `weld-runs-and-outlines` Rust test, `check-outcome-en1999-1` via `repo test-file` | not run |
| framework | case-route preparation allowance (cold cargo build outside the 900 s running budget) in `🔬️test-file/🟦️.ts` and `🔬️test-file/🏃️run/🟦️.ts` | edited, untested; `⏱️running-budget` suite not run |

Legacy-contract cases (cross-checks, indoor-comfort, scene-*, compliance, plugin tests) were handed to another agent and are untouched by me.

Helper scripts in the ticket root: `run-norm-case.sh` (one case, any facet), `run-norm-case-granted.sh` (same under `repo capacity run`), `run-oracle-all2.sh` (open EN oracle cases), `run-rust-queue3.sh`, `run-testfile-queue.sh`, `run-sequential.sh`, `replay-mutation-vector.py` (replays committed mutation vectors through the oracle engine without the test host). Results of a run are in the test cache `reports/latest/📤️results.jsonl` under the hash of `SEMIO_TEST_OUTPUT_SCOPE=norm/<name>`.

## Sweep takeover (sweep-a / sweep-b), status
- Runner: `scratchpad/en1991-oracle/worker.sh` (two lanes, `SEMIO_AGENT=sweep-a|sweep-b`, `repo test-file` per case, 3 retries on INCOMPLETE), queue `q/cases.txt` (127 cases, scene-* skipped, EN 1991 check-outcome first, then EN 1992 to 1999, mutate Rust sides, rest), verdicts appended to `q/results.tsv`. `repo run <project>:test` was abandoned: its graph slice plan (6035 MB) is never admitted.
- EN 1991 catalogue: PASS 694/694, parity 347/347 (earlier result).
- Observed so far: first cases stuck behind host capacity (`an earlier request has priority for the next reservation`, waits of 860-880 s per attempt, INCOMPLETE after 925 s and 2098 s) and one cold cargo build of 54 min. No verdict for any further case yet; none failed. Throughput is bounded by host capacity, not by the cases.

## Oracle in-process pass (2026-12-06, `scratchpad/en1991-oracle/oracle_pass.py`, no cargo, no capacity queue)

Each case's oracle adapter runs through the repository's Python host in-process over its expanded Examples rows at fundamental+quick level.

| Case | oracle in-process | Note |
| --- | --- | --- |
| 🏋️en1991/🚦️check-outcome-en1991-1 | PASS 235/235 |  |
| 🏋️en1991/↩️round-trip-en1991-1 | PASS 3/3 |  |
| 🏋️en1991/🎯️oracle-comparison-en1991-1 | PASS 11/11 |  |
| 🏋️en1991/🏋️mutate-en1991-1 | PASS 0/0 |  |
| 🏛️en1992/↩️round-trip-en1992-1 | PASS 4/4 |  |
| 🏛️en1992/🎯️oracle-comparison-en1992-1 | PASS 5/5 |  |
| 🏛️en1992/🏛️mutate-en1992-1 | PASS 0/0 |  |
| 🏛️en1992/📇️en1992-catalogue | PASS 72/72 |  |
| 🏛️en1992/🚦️check-outcome-en1992-1 | FAIL 103/251 | 148 rows expect status `pass` but the registry (`ndp/🔣️.json`, rewritten today 03:35: 243 verified / 3766 unverified) marks 27 cited EN 1992 rows unverified, so oracle (and kernel) report `unverifiedBasis`; expectation vs registry policy decision needed |
| 🔩️en1993/🔮️oracles/⏳️stress-range | not a case | oracle-source feature under `🔮️oracles/` without `adapter()` |
| 🔩️en1993/🔮️oracles/🔥️fire-utilisation | not a case | oracle-source feature under `🔮️oracles/` without `adapter()` |
| 🔩️en1993/🔮️oracles/🔩️bolt-group-ic | not a case | oracle-source feature under `🔮️oracles/` without `adapter()` |
| 🔩️en1993/🔮️oracles/🔩️joint-rows | not a case | oracle-source feature under `🔮️oracles/` without `adapter()` |
| 🔩️en1993/🔮️oracles/🥫️forming-gain | not a case | oracle-source feature under `🔮️oracles/` without `adapter()` |
| 🔩️en1993/🔮️oracles/🧊️panel-shear | not a case | oracle-source feature under `🔮️oracles/` without `adapter()` |
| 🔩️en1993/🔮️oracles/🧩️plate-and-foundation | not a case | oracle-source feature under `🔮️oracles/` without `adapter()` |
| 🔩️en1993/🔮️oracles/🧪️ductility | not a case | oracle-source feature under `🔮️oracles/` without `adapter()` |
| 🔩️en1993/🔮️oracles/🪛️fasteners | not a case | oracle-source feature under `🔮️oracles/` without `adapter()` |
| 🔩️en1993/🔮️oracles/🪜️effective-length | not a case | oracle-source feature under `🔮️oracles/` without `adapter()` |
| 🔩️en1993/↩️round-trip-en1993-1 | PASS 4/4 |  |
| 🔩️en1993/🌐️storey | PASS 6/6 |  |
| 🔩️en1993/🎯️oracle-comparison-en1993-1 | PASS 6/6 |  |
| 🔩️en1993/🏷️section-class | PASS 20/20 |  |
| 🔩️en1993/🔩️mutate-en1993-1 | PASS 0/0 |  |
| 🔩️en1993/🔭️special-parts | PASS 133/133 |  |
| 🔩️en1993/🕸️frame-eigen | PASS 41/41 |  |
| 🔩️en1993/🚦️check-outcome-en1993-1 | FAIL 285/289 | 4 rows `corr2-01..04` (1-8 4.5 joint-w3/w4 simplified and directional): oracle 0.0/missing/0.481 vs expected 1.2035/1.0943/1.2962 |
| 🔩️en1993/🧮️clauses | PASS 18/18 |  |
| 🔩️en1993/🧾️vid-checks | PASS 8/8 |  |
| 🧩️en1994/↩️round-trip-en1994-1 | PASS 4/4 |  |
| 🧩️en1994/🎯️oracle-comparison-en1994-1 | PASS 6/6 |  |
| 🧩️en1994/🚦️check-outcome-en1994-1 | PASS 96/96 |  |
| 🧩️en1994/🧩️mutate-en1994-1 | PASS 0/0 |  |
| 🧩️en1994/🧮️catalogue-en1994 | PASS 86/86 |  |
| 🪵️en1995/↩️round-trip-en1995-1 | PASS 4/4 |  |
| 🪵️en1995/🎯️oracle-comparison-en1995-1 | PASS 5/5 |  |
| 🪵️en1995/📇️catalogue-en1995-1 | PASS 77/77 |  |
| 🪵️en1995/🗂️design-case-en1995-1 | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 🪵️en1995/🚦️check-outcome-en1995-1 | PASS 102/102 |  |
| 🪵️en1995/🪵️mutate-en1995-1 | PASS 0/0 |  |
| 🪨️en1996/↩️round-trip-en1996-1 | PASS 3/3 |  |
| 🪨️en1996/🎯️oracle-comparison-en1996-1 | FAIL 2/3 | row `third-party-w3-3` names fixture `third-party-w3-3.json`, which does not exist for EN 1996 (exists for EN 1991, 1994, 1998) |
| 🪨️en1996/📇️en1996-catalogue | PASS 94/94 |  |
| 🪨️en1996/🚦️check-outcome-en1996-1 | PASS 160/160 |  |
| 🪨️en1996/🪨️mutate-en1996-1 | PASS 0/0 |  |
| 🌍️en1997/↩️round-trip-en1997-1 | FAIL 2/3 | `remove-placement`: oracle mutation engine reports the document holds no `placements` row |
| 🌍️en1997/🌍️geotechnics-en1997-1 | PASS 1/1 |  |
| 🌍️en1997/🌍️mutate-en1997-1 | PASS 0/0 |  |
| 🌍️en1997/🎯️ground-derivation-en1997-1 | PASS 10/10 |  |
| 🌍️en1997/🎯️oracle-comparison-en1997-1 | PASS 6/6 |  |
| 🌍️en1997/📇️catalogue-en1997-1 | PASS 138/138 |  |
| 🌍️en1997/🚦️check-outcome-en1997-1 | FAIL 161/164 | 3 rows bishop3d slope-S1/S2: oracle 0.2812/1.1197/0.3235 vs expected 0.3092/1.2319/0.3300 (about 10 percent, 2 percent) |
| 🫨️en1998/↩️round-trip-en1998-1 | PASS 3/3 |  |
| 🫨️en1998/🎯️oracle-comparison-en1998-1 | PASS 6/6 |  |
| 🫨️en1998/🚦️check-outcome-en1998-1 | PASS 224/224 |  |
| 🫨️en1998/🫨️mutate-en1998-1 | PASS 0/0 |  |
| 🫨️en1998/🧬️schema/🧬️schema-en1998-1 | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 🪶️en1999/↩️round-trip-en1999-1 | FAIL 2/3 | `remove-member`: oracle engine reports no `buildings[].members` in the document |
| 🪶️en1999/🎯️oracle-comparison-en1999-1 | PASS 3/3 |  |
| 🪶️en1999/🚦️check-outcome-en1999-1 | FAIL 121/126 | 5 rows (fat-1 utilisations 0.848 vs 0.628, fire 1e6 vs 2e6, fat 0.353 vs 0.0, 30.2 vs 8.32, 2.18 vs 1.61) |
| 🪶️en1999/🪶️mutate-en1999-1 | PASS 0/0 |  |
| ⚡️din18599/⚡️mutate-din18599-1 | PASS 0/0 |  |
| 🌬️din16798/🌬️mutate-din16798-1 | PASS 0/0 |  |
| 🏭️vdi3805/🏭️mutate-vdi3805-1 | PASS 0/0 |  |
| 📇️iso16757/📇️mutate-iso16757-1 | PASS 0/0 |  |
| 🧱️din4108/🧱️mutate-din4108-1 | PASS 0/0 |  |
| ⚖️compliance/⚡️incremental-evaluation/🥒️scenarios | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| ⚖️compliance/📐️quantities-clauses-and-text/🔢️units/🔢️units | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| ⚖️compliance/🌍️i18n-mutations | FAIL 0/1 | adapter registers no oracle handler (legacy, not converted) |
| ⚖️compliance/🌐️i18n-sinks | FAIL 0/1 | adapter registers no oracle handler (legacy, not converted) |
| ⚖️compliance/🏷️binary-tags | FAIL 0/1 | adapter registers no oracle handler (legacy, not converted) |
| ⚖️compliance/📍️check-stations | FAIL 0/1 | adapter registers no oracle handler (legacy, not converted) |
| ⚖️compliance/📏️path-budget | FAIL 0/1 | adapter registers no oracle handler (legacy, not converted) |
| ⚖️compliance/🔖️handle-paths | FAIL 0/1 | adapter registers no oracle handler (legacy, not converted) |
| ⚖️compliance/🔖️ndp-adoption | FAIL 0/5 | adapter registers no oracle handler (legacy, not converted) |
| ⚖️compliance/🔖️ndp-library-evidence | FAIL 0/4 | adapter registers no oracle handler (legacy, not converted) |
| ⚖️compliance/🔖️ndp-registry-law | FAIL 0/2 | adapter registers no oracle handler (legacy, not converted) |
| ⚖️compliance/🔖️ndp-registry | FAIL 0/15 | adapter registers no oracle handler (legacy, not converted) |
| ⚖️compliance/🧭️ownership | FAIL 0/5 | adapter registers no oracle handler (legacy, not converted) |
| ⚖️compliance/🧱️source-budget | FAIL 0/3 | adapter registers no oracle handler (legacy, not converted) |
| ⚖️compliance/🧷️kind-kebab | FAIL 0/3 | adapter registers no oracle handler (legacy, not converted) |
| ⚖️compliance/🩹️remedy-law | FAIL 0/3 | adapter registers no oracle handler (legacy, not converted) |
| ⚖️compliance/🧰️design-case/🥒️scenarios | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 📇️registry/🧬️contract/🖥️app-surface/⌨️command-args-and-dispatch/⌨️command-args-and-dispatch | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 📇️registry/🧬️contract/🖥️app-surface/⌨️shortcut-dispatch/⌨️shortcut-dispatch | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 📇️registry/🧬️contract/🖥️app-surface/🌲️outliner/🌲️outliner | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 📇️registry/🧬️contract/🖥️app-surface/🎹️view-steps/🎹️view-steps | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 📇️registry/🧬️contract/🖥️app-surface/🏳️check-parameters/🏳️check-parameters | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 📇️registry/🧬️contract/🖥️app-surface/🔌️shell-hooks/🔌️shell-hooks | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 📇️registry/🧬️contract/🖥️app-surface/🔖️field-meta/🔖️field-meta | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 📇️registry/🧬️contract/🖥️app-surface/🕹️direct-manipulation/🕹️direct-manipulation | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 📇️registry/🧬️contract/🖥️app-surface/🗂️design-case-surface/✏️case-edits/🥒️scenarios | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 📇️registry/🧬️contract/🖥️app-surface/🧰️entity-editing/🧰️entity-editing | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 📇️registry/🧬️contract/🖥️app-surface/🪄️selection-mirror/🪄️selection-mirror | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 📇️registry/🧬️contract/🖥️app-surface/🪟️visual-windows/♿️accessibility/🌐️i18n-census/🌐️i18n-census | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 📇️registry/🧬️contract/🖥️app-surface/🪟️visual-windows/♿️accessibility/♿️accessibility | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 📇️registry/🧬️contract/🖥️app-surface/🪟️visual-windows/✅️checks/✅️checks | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 📇️registry/🧬️contract/🖥️app-surface/🪟️visual-windows/🎨️themes/🎨️themes | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 📇️registry/🧬️contract/🖥️app-surface/🪟️visual-windows/📈️diagrams2d/📈️diagrams2d | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 📇️registry/🧬️contract/🖥️app-surface/🪟️visual-windows/📱️device-profiles/📱️device-profiles | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 📇️registry/🧬️contract/🖥️app-surface/🪟️visual-windows/🧊️viewport3d/🧊️viewport3d | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 📇️registry/🧬️contract/🖥️app-surface/🪟️visual-windows/🧾️properties/🧾️properties | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 📇️registry/🧬️contract/🖥️app-surface/🫧️live-lanes/🎛️editor-wiring/🎛️editor-wiring | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 📇️registry/🧬️contract/🖥️app-surface/🫧️live-lanes/🫧️live-lanes | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 📇️registry/🧬️contract/🖥️app-surface/🫧️live-lanes/🧵️lane-runtime/🧵️lane-runtime | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| ⚖️en1990/↩️round-trip-en1990-1 | PASS 3/3 |  |
| ⚖️en1990/⚖️mutate-en1990-1 | PASS 0/0 |  |
| ⚖️en1990/🎯️oracle-comparison-en1990-1 | PASS 5/5 |  |
| ⚖️en1990/📇️catalogue-en1990-1 | PASS 63/63 |  |
| ⚖️en1990/🚄️rail-and-overrides-en1990-1 | PASS 15/15 |  |
| ⚖️en1990/🚦️check-outcome-en1990-1 | PASS 141/141 |  |
| ⚡️din18599/🔮️cross-checks | PASS 130/130 |  |
| 🌬️din16798/🌡️indoor-comfort | PASS 147/147 |  |
| 🌬️din16798/🔮️cross-checks | PASS 51/51 |  |
| 🏭️vdi3805/🔮️cross-checks | PASS 10/10 |  |
| 📇️iso16757/🔮️cross-checks | PASS 13/13 |  |
| 🧱️din4108/🔮️cross-checks | PASS 35/35 |  |
| 🧪️tests/📥️insert-bindings | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 🧪️tests/🔗️demo-referential-integrity | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 🧪️tests/🧬️mutation-aggregate | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 🧪️tests/🧭️edit-bindings | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 🧪️tests/🧭️payload-bindings | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 🧪️tests/🧾️operation-consistency | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 🧪️tests/🩹️sparse-patch | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 🧪️tests/🪆️nested-edit | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 🧮️mechanics/🧮️mechanics | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |
| 🪟️viewport/🎚️config/🎚️config | no oracle adapter | no `🐍️.py` beside the feature (scene-*/legacy/cross-checks or Rust-only) |

## Oracle in-process pass, update (after the coordinator decisions)
Result of `oracle_pass.py`: 79 cases PASS, 3088 of 3099 scenarios; 37 without Python adapter; 10 EN 1993 `🔮️oracles/*` features are oracle sources, not cases; 1 case FAIL: EN 1997 check-outcome bishop3d (3 rows, left to a separate agent). EN 1993 joint 4.5 and EN 1999 fatigue/fire now pass in the pass (fixed concurrently by others).
- EN 1992 check-outcome: PASS 251/251. 144 expectations changed `pass` -> `unverifiedBasis` (each row cites at least one registry row with status `unverified`, e.g. `ndp.en1992.m-01.*`, `v-0x.*`, `sl-02.1`, `sl-06.1`; the kernel rule and the oracle `FAMILIES.basis` agree), plus `pass-v31-01` and `pass-v31-03`. The 4 EN 1992-2/-3 rows (`v31`: bridge fatigue `en1992-2.6.8`, liquid crack `en1992-3.crack`) had no oracle at all: added `bridge_and_liquid_rows` to the oracle (Delta sigma_s over 162.5 MPa/1.15; w_k = s_r,max (eps_sm - eps_cm) with k_t 0.4 and alpha_e = E_s/22 GPa over the Table 7.105 limit 0.2 mm falling to 0.05 mm between h_D/h 5 and 35) and CITES rows `f-03.1`, `lq-01.1` (both unverified). Other standards' check-outcome cases showed no status mismatch.
- EN 1997 round-trip `remove-placement` and EN 1999 `remove-member`: not an engine mapping bug. They failed only when my in-process runner reused the shared mutation engine module (`🐍️`) after other standards; in a fresh process (as the real host runs each case) they pass 3/3. The runner now clears the engine modules between cases; whole pass is green for all 12 round-trip cases.
- EN 1996 oracle-comparison: row `third-party-w3-3` removed (no genuine published third-party reference exists for that case and the fixture was never authored; not invented).
- Compliance cases (13): all declare `@no-oracle-norm-repository-source-laws`; the runner now runs them in the subject role (Python): 13/13 PASS (51 scenarios).
