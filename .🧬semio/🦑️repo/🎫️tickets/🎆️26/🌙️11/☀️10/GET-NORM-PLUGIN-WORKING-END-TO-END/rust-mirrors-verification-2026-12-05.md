# Rust mirrors verification 2026-12-05

Scope: the Rust edits of tonight's scheduler, writer, agent-sessions and host-capacity changes. All of them are mounted into one crate, `semio-framework-repo-cli` (the installed `repo` binary's fast path): `🗓️scheduler/⏱️tick/🦀️.rs`, `🗓️scheduler/🔒️writer/🦀️.rs`, `🪪️agent-sessions/🦀️.rs`, `🌡️host-capacity/📏️decision/🦀️.rs`, `📏️decision/🎫️queue/🦀️.rs`, `🎫️gate/📖️status/🦀️.rs`. No other crate includes them.

## Verdicts

| Check | Verdict |
| --- | --- |
| `repo cargo --store=shared --configuration=prototype --parallelism=1 -- check -p semio-framework-repo-cli` | **Passes**: `Finished prototype profile in 81m 22s`, 0 errors, no warning located in any of the six files (the warnings printed come from unrelated crates such as `source-turn` and `control-contract`). No Rust change was needed. |
| Rust tests `-- test -p semio-framework-repo-cli --lib` | **Not run: refused before the compiler** (`Rust crate semio-framework-repo-cli exceeds its source boundary before the compiler: 160 of 192 files, 3696008 of 3145728 bytes`). |
| TS to Rust parity by reading (no compiler needed) | Equal, see below. |

An earlier check run (before the one above) stopped on two resolution errors in `⌨️cli/🧭️repo-cli/🏃️script-runtime/stage_lock.rs` (`semio_framework_repo_stage_lock` unresolved): another agent was adding that crate and its `Cargo.toml` dependency at that moment (the workspace `Cargo.toml` changed mid run). The re-run on the later tree resolved it. Resolution errors stop rustc before type checking, so only the second run counts as a verdict for our files.

## Why the Rust tests could not run

The test unit of the crate (`cfg(test)` closure of `lib`) is over the default source boundary: my local closure audit (`closure.py`, macOS cfg) lists 263 files and 4.83 MB for `test lib[cfg(test)]` against 2.54 MB for the build unit (the boundary is 3 MiB and 192 files, the crate declares no override). So `cargo test -p semio-framework-repo-cli` cannot start regardless of tonight's edits: the six files together add under 100 KB, the scheduler fixture is 35 KB. Another agent is currently splitting the crate (new dependencies `semio-framework-repo-stage-lock`, `semio-framework-repo-fleet-output`, `semio-os-mcp-warm-ingress` appeared in its `Cargo.toml` during this run), which is the right fix: tests over the boundary need a companion tests crate (as in `crate-boundary-splits-2026-12-05.md`). I did not raise a manifest limit, did not run cargo outside `repo`, and did not touch the shared `Cargo.toml`.

The Rust tests that would run once the crate fits: `pause_tests` in `⏱️tick/🦀️.rs` (they now include the new scenarios `aged-head-backfill-yields` and `aged-head-strict-reservation` from the shared fixture, with `shedding` false) and the host-capacity decision and gate-status tests.

## Parity by reading (TS to Rust)

- Tick (`decideTickV1` against `tick::apply`): shedding break (`running.len() >= maxConcurrent || shedding && !running.is_empty()`), service jobs excluded from the work count, `cap = max(maxPerAgent, ceil(maxConcurrent / owners))` (the TypeScript `|| maxConcurrent` fallback for zero owners cannot be reached when a non-service job is eligible), `underShare` with the extra planning allowance, lane limit, the fairness fallback, and the yield window (`head` aged at least two aging periods: `newer` reservations since the head was submitted plus candidate plus head within the budget) are equal.
- Writer passes `shedding = false` (documented: the Rust writer serves only `repo scheduler cancel|prioritize`).
- Capacity: `with_unmanaged` without foreign, `reserve_end` from `starvedMilliseconds`, head-of-line yield in `queue-order`, barrier soft window `waited >= bypass && (waited < backfill || waited >= reserve_end)` are equal to `decideHostCapacityV1`. The only caller of `with_unmanaged` (gate status) is updated.

Not verified: behaviour at run time (`SEMIO_NATIVE_CAPACITY_EVALUATOR` equality, agent-sessions `SEMIO_AGENT`) because the tests could not be compiled; the TypeScript side of these suites was already run by the authors with the Python oracle.

## Files changed

None. Scratch only: `/private/tmp/claude-501/-Users-ueli-Documents-semio/3f533096-66fa-406b-bfca-6f35e6c7e9a3/scratchpad/rust-mirrors/` (`check.err`, `check2.err`, `test.err`).
