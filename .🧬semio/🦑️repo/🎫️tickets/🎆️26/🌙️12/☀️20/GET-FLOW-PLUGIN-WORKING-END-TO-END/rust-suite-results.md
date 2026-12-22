# Flow Rust suites (2026-12-22)

**No Flow Rust test was compiled or run. There is no `test result` line, so no suite counts as passing.** No product or test code was changed.

`F` = `✏️s/🔌️plugins/🌊️flow`, `X` = `F/🧩️extensions`, `T(x)` = `X/x/🧪️tests/🔬️extension-guest-standalone/🦀️.rs`.

## Refusals seen

| # | Command | Result |
|---|---|---|
| R1 | `repo test-file --remote-only T(primitive)` | exit 75: `no sealed group covers its kernels … the promotion that would build one did not finish (reason: promotion-in-flight)` |
| R2 | `repo cargo --store=shared --configuration=prototype --parallelism=2 -- test --manifest-path X/🔤️primitive/📦️packages/🦀️rust/Cargo.toml -p semio-s-plugin-flow-primitive --lib` | exit 2, twice: `Repository Cargo ingress unavailable: the installed repo is older than the checkout's Cargo contract … [stale-binary-contract]` |
| R3 | `repo test-file T(primitive)` (local) | 0 passed, 1 failed: `test-file-cargo-test failed (2)`, same `[stale-binary-contract]`; waited for a fleet machine first (`queue-timeout`). A first try ended with exit 1 on `No sealed partition group of the door 🚪️entry/🟦️.ts is usable here` |
| R4 | `repo test-file --remote-only T(primitive) T(text)` | 0 passed, 2 failed: `remote execution required; no local run: fleet-saturated` |
| R5 | `repo test-file --remote-only T(primitive)` | 0 passed, 1 failed: `remote execution required; no local run: no-idle-machine` |

The "failed" counts in R3–R5 are refused test files, not failing Rust tests.

## Per crate

| Crate | Attempted | Passed / failed / ignored |
|---|---|---|
| semio-s-plugin-flow-primitive | R1, R2, R3, R4, R5 | not run |
| semio-s-plugin-flow-text | R4 | not run |
| semio-s-plugin-flow-list, -logic, -math, -dictionary, -bim, -draw | not attempted (same ingress) | not run |
| semio-s-plugin-flow-brep, -brep-tests | not attempted | not run |
| semio-s-artifact-flow-flow and its editor, unit-test, inferences crates | not attempted | not run |

The `repo` binary (`~/.local/bin/repo`, dated Dec 19) was still unchanged after more than two hours. Another agent owns its repair; its `repo-mcp:install` retries were still starting.

## Reading of the unverified edits in `editor-defect-fixes.md`

Read, not compiled. No defect seen in what was checked:
- `rows_for_items` returns `Option<usize>`, matching the `?` uses in `🧰️direct-store-command-work`.
- 257 preview-off ids exceed `FLOW_STORE_MAX_MUTATION_ITEMS` (256), so `extent` is `None`, matching the fixture's `interactive-job.command-unmeasurable`.
- The `fixture_text!` paths resolve from each crate's manifest directory; the fixture file exists.
- The inferences package declares the dependencies the new manifest test imports.

Not checked: the logic and math diffs line by line, and every runtime behaviour.

## To run once Cargo works

`repo cargo --store=shared --configuration=prototype --parallelism=2 -- test --manifest-path <crate>/Cargo.toml -p <crate> --lib`, one at a time: primitive, text, list, logic, math, dictionary, bim, draw; then `-inferences`, `-unit-tests`, the other artifact crates; then brep.

## Fleet pass, 04:37–04:46 CET (still no `test result:` line)

`fleet status --section=hosts` listed g1-m01, m03, m04, m10, m17, m18, m20 as `free`. That did not mean a worker accepts a test job.

Probe: `repo fleet run --on=<worker> --language=en test-file -- X/🔤️primitive/🧪️tests/🔬️extension-guest-standalone/🦀️.rs` (exit 2 each; 0 tests run). `repo fleet` output printed no source snapshot id.

| Worker | Message |
|---|---|
| any | `Fleet execution infrastructure failed. 14 No other machine can take the action; run the action locally` |
| g1-m04 | `scheduler has no registration for g1-m04` |
| g1-m10 | `declined (refused; execution: queue-timeout)`, `no worker could take the operation: queue` |
| g1-m11 | `No compatible worker can accept this action (17 workers, 16 compatible (pinned to g1-m11), 2 with headroom, 0 eligible; g1-m11 excluded by headroom)` |
| g1-m12 | `no ready checkout candidate for g1-m12: working` |
| g1-m17 | `scheduler has no registration for g1-m17` |
| g1-m18 | `declined (refused; execution: queue-timeout)`, `no worker could take the operation: queue` |
| g1-m20 (coordinator) | `worker-checkout-unavailable`: `no ready checkout candidate for g1-m20: working` |

Earlier in the same pass:
- `fleet_run_test_file` (text), worker `any`: `17 workers, 16 compatible (pinned to g1-m17), 0 with headroom, 0 eligible; g1-m17 excluded by absent`.
- Same, worker g1-m10: `g1-m10 excluded by memory: 1426 of 3072 MB`.
- `repo test-file --remote-only` (primitive, coordinator's run), snapshot `sha256:1bd0eaea4ced`: 0 passed, 1 failed (refused): `no-idle-machine: No other machine has headroom … (no readiness record)`.
- Same (list), snapshot `sha256:7c3017aa3328`: exit 1 after `No sealed partition group of the door 🚪️entry/🟦️.ts is usable here`.
- Same (list), snapshot `sha256:969b423aad04`: exit 75 (`1 of the 391 files this command used changed on the live tree while it ran`), no test output.
- Same (text, logic): stopped by me before a result.
- `fleet why-not-ready`: `The fleet store could not be read.`

## Prepared for a later run

`rust-fleet-targets.json` lists one test file per Flow Cargo test target (found by `test-file --dry-run`). `python3 -I rust-fleet-runner.py <minutes> [<name>...]` submits them two at a time with `--remote-only` and retries until each has a `test result:` line or a compile error. It is stopped now.

Beyond the crates above, the dry run shows test targets in: flow artifact (lib and two integration tests), command-retirement-tests, diff, editor-leaves, editor-publication, editor-retained, mutations, schema, inferences unit tests (`-tests`), unit-tests-2, viewer, brep-tessellation and 14 `brep-tests` integration targets.
