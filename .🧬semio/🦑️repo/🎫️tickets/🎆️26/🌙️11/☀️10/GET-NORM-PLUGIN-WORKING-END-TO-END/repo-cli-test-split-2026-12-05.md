# Repo CLI test split 2026-12-05

Scope: phase 1 only. `repo cargo … test -p semio-framework-repo-cli --lib` is refused before compiling (test unit about 4.8 MB and 263 files against the 3 MiB / 192 files row). No other agent was splitting the test closure (checked: no companion crates, only unrelated MCP and entrypoint edits). The plan in `SEMIO-MCP-WORKING-END-TO-END/🔎️repo-cli-crate-split.md` was never executed, and its claim that scheduler and resident have no coupling is wrong (they use `session_store`, `run_record`, `script_runtime`, `version`, `host_profile`, `store_gate`).

## Mechanism

Companion test crates mount the existing test modules from the production tree and reach the lib only through an explicit seam: a `#[doc(hidden)] pub mod seam` per tested module, aggregated in `repo_cli::test_seam` (`sessions`, `host_capacity`, `scheduler`). Seams re-export explicit names only (no wildcards); the re-exported items were widened to `pub`. Inline test modules were cut into `🧪️tests/…/🦀️.rs` files (bodies unchanged, only `include_str!` paths re-relativised; the lock-queue test additionally uses `super::snapshot::say` and `Owner` instead of `super::super::super::…`).

| Companion crate | Tests | Seam |
| --- | --- | --- |
| `semio-framework-agent-sessions-tests` | registry, ancestry, sandbox reclaim | `test_seam::sessions` |
| `semio-framework-host-capacity-tests` | exclusive-key vectors, idle grant report | `test_seam::host_capacity` |
| `semio-framework-repo-scheduler-tests` | tick (incl. aged-head scenarios), store, lock queue, native status | `test_seam::scheduler` |

Registered in root `Cargo.toml` and `🧰️framework/Cargo.toml` members, `📋️build-owners.json`, each with `📋️project.json`. The host-capacity companion carries the 1.2 MB fixture, so `⚡️caching/🔣️policy.json` has a `unitLimits` row (test, 1572864 B, 32 files, 4000 lines); the unit measures 1,231,718 B (78%). It is a new row for a new unit, no existing limit was raised.

## Ratios (source-boundary closure, macOS cfg, `source-boundary-audit.py` closure code)

| Unit | Files | Bytes | Ratio |
| --- | --- | --- | --- |
| repo-cli lib build | 177 | 2,516,115 | 92.2 percent (files), 80.0 percent (bytes) |
| repo-cli lib test, before | 263 | 4,829,219 | 137 / 154 percent |
| repo-cli lib test, after phase 1 | 251 | 3,529,885 | 130.7 / 112.2 percent |
| sessions companion | 6 | 29,625 | within the default |
| host-capacity companion | 7 | 1,231,718 | 78 percent of its row |
| scheduler companion | 11 | 65,224 | within the default |

The 85 percent target is not reachable by moving tests: with every test removed the lib is its build unit, 177 of 192 files (92.2 percent). The lib test unit also stays refused until about 59 more test-only files leave it (74 remain, about 1 MB: script_runtime 12, tools 11, resident 7, run_and_projection tests 7, entrypoint fixtures 7, launcher 8, help 3 incl. the 840 KB fixture, version 2, fleet 2, limits/typecheck/file-claims 8).

## Follow-up (not started): production split

To get under 85 percent at least 14 production files (about 163 files) must leave the lib:

1. Foundation crate `repo-cli-state`: `session_store` (12 files, leaf, but its closure is 328 KB because of shared schemas, so it needs a policy row or a schema split), `machine_state`, `run_record`, `version`, `host_profile`, `store_gate`, `owned_child`. Lib re-exports them with `pub use … as <name>` so `crate::repo_cli::session_store::…` paths keep working; `pub(crate)`/`pub(super)` items become `pub`.
2. Leaves on top of it: `lease_status` (10 files), `resident` (8), `host_capacity` plus `capacity_observation` (about 18), scheduler core (`tick`, `store`, `snapshot`, `writer`; split the helper functions out of `⌨️command/🦀️.rs`), `fleet`. Each carries its tests unchanged, which makes the seams unnecessary.
3. `script_runtime`, `tools`, `entrypoint` (hot, concurrent MCP edits) stay in the lib until the foundation exists. Tools tests hard-code the manifest depth (`ancestors().nth(7)`) and need a registry-path lookup before they can move.
4. Then drop the temporary repo-cli `kind: test` row if the test unit fits the library row.

## Verdicts

Pending: the job `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-framework-agent-sessions-tests -p semio-framework-host-capacity-tests -p semio-framework-repo-scheduler-tests` is queued (position 11, log `/private/tmp/claude-501/-Users-ueli-Documents-semio/3f533096-66fa-406b-bfca-6f35e6c7e9a3/scratchpad/repo-cli-split/phase1-test.log`). Results are appended below when it finishes.

## Verdicts (job finished, snapshot sha256:42582f47eb57; 112 min wall time incl. queue)

All three companions and the repo-cli lib compiled on the first run (no seam or import errors). Command: `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-framework-agent-sessions-tests -p semio-framework-host-capacity-tests -p semio-framework-repo-scheduler-tests`.

| Crate | Result |
| --- | --- |
| `semio-framework-agent-sessions-tests` | 8 passed, 0 failed |
| `semio-framework-host-capacity-tests` | 2 passed, 0 failed (exclusive-key vectors, idle grant report) |
| `semio-framework-repo-scheduler-tests` | 8 passed, 1 failed |

The failure is `tick::pause_tests::extra_planning_admission_matches_scenarios`, scenario `aged-head-backfill-yields` (start list differs: `strict` starts at 1500 instead of 2500, `yield2` at 2700 instead of 2800, and `big` and `fat` never start). Cause: the scenario carries its own policy (`agingMs` 1000, `maxConcurrent` 8, `maxPerAgent` 8) that the TypeScript `decideTickV1` receives as a parameter, but the Rust mirror reads the authored policy through the global `policy()` in `tick::apply`, `snapshot::effective` and `store`; the test cannot inject the override, so with the authored `agingMs` nothing in the scenario ages. This is a real gap of the Rust mirror (the aged-head scenarios were added to the Rust filter in the previous change but never ran, because the crate was refused), not a seam problem. Fix (not done, production change): thread a policy argument through `tick::apply`, `snapshot::effective`/`pick` and the store reads, and have the test merge `row["policy"]` over the authored policy. The test was left unchanged and failing on purpose.

The run noted that 239 of its input files changed on the live tree while it ran (first `Cargo.lock`, written by the run itself and by other agents); the result describes the snapshot.

## Policy threading and final verdict (snapshot sha256:b2d31051985e)

Coordinator-approved production change: the scheduler policy is now an explicit argument, matching the TypeScript `decideTickV1` signature. `tick::apply(policy, …)`, `tick::record(policy, …)`, `store::apply(policy, …)` (with `finish`), `snapshot::effective(policy, …)` and `snapshot::pick(policy, …)` read no global; the writer, the store journal fold and `snapshot::queue` pass the authored `policy()`. The tick test merges each scenario's `policy` over the authored policy. Residual global reads: `service_cost` (store `submitted` weights) and the snapshot projection limits, none of which the scenarios override.

Command: `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-framework-agent-sessions-tests -p semio-framework-host-capacity-tests -p semio-framework-repo-scheduler-tests`

| Crate | Result |
| --- | --- |
| agent-sessions-tests | 8 passed |
| host-capacity-tests | 2 passed |
| repo-scheduler-tests | 9 passed (includes `aged-head-backfill-yields` and `aged-head-strict-reservation`) |

19 of 19 pass and `repo --help` prints its usage. Two earlier attempts of this run failed to compile the lib: the two writer call sites of `tick::record` (mine, fixed) and `decision/🎫️queue/🦀️.rs:164`, where another agent's in-progress change gave `charge::unrealized` a second `held` argument; I made the behaviour-preserving call `charge.unrealized(row, observed(row))` there, the owner of the foreign-accounting change should confirm that `held` value. The run reported 98 input files changed on the live tree meanwhile; the result describes the snapshot.
