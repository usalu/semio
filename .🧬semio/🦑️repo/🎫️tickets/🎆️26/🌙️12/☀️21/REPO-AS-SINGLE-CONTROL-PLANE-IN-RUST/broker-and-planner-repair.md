# Repair of the failing Rust packages (broker, test-file planner, MCP, job context)

Abbreviations: L = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`, B = `L/🏃️process/🦀️cargo/🛤️native/🛰️broker`,
A = `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission`, TF = `L/🏗️build/🔬️test-file`, J = `🧰️framework/🔨️modules/🧵️job`.

## Final results

- `JOBS=2 sh native-test-crates.sh broker-test repo-cargo-broker repo-test-file-plan repo-compiler-scheduler repo-mcp`: 196 passed, 0 failed.
- `semio-framework-job-context --features testkit` in a refreshed scratch copy, with `RUST_MIN_STACK=67108864` (the value of `.cargo/config.toml`)
  and the root markers `package.json`, `📋️project.json`, `MODULE.bazel`: 91 passed, 0 failed. The scratch copy (2.1 GB) is deleted.
- The TypeScript tests were run later; see "Follow-up with bun".

## Broker

| Failure | Kind | Evidence | Change |
|---|---|---|---|
| `growth_port_requires_the_exact_owned_wrapper_birth` | lost code | older copies of `🔖️attempt/🦀️.rs` in `.cache/f/lost` have `peer.pid != root.pid` | root pid refused again |
| warden `cold_bootstrap…` ("lost" not "bootstrap") | lost test fixture | a newer lost copy of `warden.tsv` says `lost` and has 3 more rows, matching the code; oracle: 13 rows match SQLite | fixture restored |
| `scheduling_holds_a_lost_preexisting_warden_feed…` | outdated test | the publication pid must own the warden lock | test writes the lock and the pid |
| `Frame::attached` never used | caller superseded | its caller was the removed single-unit `AttachedUnit`; the exchange duplicated its format | exchange uses it |
| `the_broker_laws_equal_the_typescript_vectors` | real fault | TypeScript freezes only with `budgetBytes > 0` | same rule in Rust |
| `the_embedded_admission_subset_equals_the_full_schema` | real fault (schema drift) | warden-feed sentences only in the broker schema | added to the full schema |
| `growing::` queue line tests | feature missing | test (commit 779), TS duplex test and Python oracle expect `progress`; no implementation in any commit, lost or captured copy | `progress`/`growing` in schema, both brokers, wrapper; tempfail window restarts; new vectors `tempfail-windows.tsv`; protocol digest and headroom vectors updated |
| `a_waiter_whose_shared_growth_is_returned_is_refused_and_can_rebook` | real fault | waiter stayed queued above the shrunk grant; no lost code found | native broker refuses it (retryable) |

The stranded-waiter difference named here is closed; see "Follow-up with bun".

## Test-file planner

| Failure | Kind | Evidence | Change |
|---|---|---|---|
| `direct_and_workspace_planning_share_bounded_manifest_observations` | lost code | lost copy checks cancellation before the cache | order restored |
| `public_go_cohort…` (artifact dir) | environment | the script put test artifacts outside the checkout | `native-test-crates.sh` now sets a folder in the ticket |
| `public_go_cohort…` (next assertion: unrelated suite table) | lost code | lost copy of `🐹️go/🦀️.rs` records only the tables read | restored `direct_plan_with_table_reads` use |
| nested suite, `🧾️mismatch` | real fault | `🧰️tools/🗜️runtime/🔣️.json` pinned a registry of 95958 bytes, registry has 96957 | regenerated (same tool ids; Python stand-in for `bun 🟦️.ts`) |
| nested suite, `🔐️descriptors` | real fault and outdated fixture | the oracle had no `__main__`, so `--affected` refused it as orphan; the adapter is no member since commit 2dab52f8517 | entry point added; fixture names the oracle; Rust and TypeScript tests compare the exact routes |

## MCP

`build_report_schema_is_listed_and_serves_the_authored_document`: real fault. Test and fixture exist, no registration of
`repo://build-report-schema` in any commit, lost or captured copy. The listing is neither paged nor filtered. Registered in `🏗️build-surface/🦀️.rs`.

## Job context

| Failure | Kind | Evidence | Change |
|---|---|---|---|
| `an_unadmitted_quote_runs_nothing_and_charges_nothing` | outdated test | effects use `ClockStride::nested()` (documented: a loan reuses the step's reading), so a clock jump is unseen until the step observes it | test calls `cx.observe_step_clock(now())` |
| `original_context_retirement_after_cancel…` (OwnershipLimit) | outdated test | an unquoted receiving scope gets half the turn (`unquoted_receiving_grant`), under the 2048 bytes of one step | setup steps quote their floor; the turn grant is unchanged |
| corpus test, `native_parent_survives…` stack overflow | copy only | pass with root markers and the configured stack size | none |

Open: `with_original_effect_at` does not write its stride back, so a step that only runs effects never reads the clock again.
This follows the documented rule of `nested()`; fuel still bounds the step.

## Process notes

- Auto mode refused `git show HEAD:<test file> > <test file>`. It was not done another way; the file was changed by forward edits.
- One job-context cargo run (own target folder) overlapped another agent's native build.

## Follow-up with bun

### Done
- Stranded waiter: TypeScript now refuses it as soon as shared growth is returned (retryable). Both brokers exempt serial waiters, which run alone by design.
  Shared case `A/🧪️tests/📈️growth/shrunk-grant.json`, read by one Rust and one TypeScript test.
- Grown report: TypeScript and `L/.../🌱️growth/🦀️.rs` report the grant plus what was really booked (`growth-credit.json`, now read by both).
- Native growth `waitMilliseconds` 300000 → 900000 in `🌱️growth/🧬️schema/🔣️.json` and `🧬️schema/growth.json` (the admission schema is the stated source).
- `🌱️growth/🔐️pending/🧪️tests/🦀️.rs` did not compile (`parse::<usize>()`).
- Tool runtime form: the bun generator output is byte-identical to the Python result (429 bytes).
- `native-test-crates.sh`: per-run artifact folder, removed on exit; INT and TERM now end the script.
- Native: test-file-plan, cargo-broker, cargo-growth, compiler-scheduler, repo-mcp: 217 passed, 0 failed.

### TypeScript tests that still fail
- `📈️growth/🟦️.ts`, 2 tests "unreadable sample": they demand that the broker waits and does not ask while the free memory is unknown.
  The `🧱️grant-timeout` corpus row "oversized cold forecast" demands that the unit is served with an unknown sample, and the native broker asks at once.
  The production port omits the key when unreadable, so both laws cannot hold without a decision. No wait was added.
- About 20 files of the admission and test-file trees (93 files: 549 tests passed, 38 failed in the first full run). Examples: `🪝️offload-hook` wants `Policy.offloadHook`,
  which no captured tree or lost copy holds; `🏝️alone` wants a tolerance the schema does not declare; `🧭️runner` lists test files of others with no rule.
  A run on a tree captured before these edits fails the same admission tests (first error differs for one grant-timeout row: it now times out waiting instead of finding no peak hint).
  The test-file comparison on that tree is weak (no `.git`, no Python environment); those failures lie in code or files these edits do not touch.
- `🏗️build-surface/flag-contract.test.ts`: 3 tests, `remote-cache status` and `run-record` `--json` not in the command catalogue.
- Not run: the duplex helper (no test imports it; it needs a scheduler binary that only the repository launcher builds).

## Admission and test-file test files (second round, 2026-12-22)

The kind and evidence of each failing file, the patches that wait for "install done", their order, the crates and test files to run after them, and what is still open are in `ports/broker-2/plan.md`.
