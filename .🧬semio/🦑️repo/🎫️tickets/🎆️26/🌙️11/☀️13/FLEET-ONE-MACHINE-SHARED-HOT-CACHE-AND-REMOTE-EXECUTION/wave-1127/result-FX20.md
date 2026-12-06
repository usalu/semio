ready to land: FX20 (3 files, solo) and R8f (restage of R8e, after FX20,G1n); precheck OK for both (12/05 16:50); cargo check lib + --tests clean on a live+FX20+R8f overlay

## Confirmed on live (16:15)
`cargo check -p semio-framework-repo-cli` (nightly-2026-07-20, private target, `CARGO_BUILD_RUSTC` set, empty wrapper) fails with 3 errors, not 1:
- `scheduler/🔒️writer/🦀️.rs` 164 and 175: `tick::record` called with 3 args, now `record(policy, state, written, event)`.
- `host-capacity/📏️decision/🎫️queue/🦀️.rs` 164: `charge.unrealized(row)`, now `unrealized(grant, held)` (charge/🦀️.rs changed 14:59).
- Tests only: `⌨️cli/🧪️tests/🧪️test-verb-planning/public.rs` `run_on_root` lacks the new `process: bool` argument.

## Cause
The peer refactor threads the scheduler policy explicitly (`store::apply`, `tick::apply`, `tick::record`, `snapshot::*` take `policy: &Value`); the writer's `cancel`/`prioritize` were missed. The only `tick::record` callers on live are those two (grep over all `.rs`). `git log` shows only the 06-04 commits: the refactor is uncommitted working-tree state, so the commit that changed it cannot be named.

## FX20 (/Users/ueli/semio-wave-sp/1205/FX20/stage)
- writer: both `tick::record(policy(), state, events, ...)`, same `policy()` the writer's `tick::apply` calls already pass.
- queue decision: `charge.unrealized(row, observed(row))`, the previous behaviour (old body read `observed(grant)`). `committed()` already delegates to `committed_with`.
- test-verb-planning test: `run_on_root(..., Some(&root), false)` (the `run_with` value for tests).
- Added to `solo.txt`, queued at the head of `queue.txt`.

## R8f (was R8e; /Users/ueli/semio-wave-sp/1205/FX20/r8f, after FX20,G1n)
Intent (result-RS56): typed lost cause and reason code on the lost event and finished job, warden cancel as owner-gone detail, `grace` export, one neutral fixture. Live conflicts were the policy threading on `💾️store`, `🔒️writer`, `⏱️tick` and `tests/⏱️tick`. Merged by hand: `finish(policy, ...)` with the carried reason, `tick::apply(policy(), ..., &ticket_owner, &ticket_ended, load)`, `apply(policy: &Value, ..., ended, load)` with `record(policy, ...)`, test `apply` calls with `policy()`/`&merged`. Writer base = FX20 tree (chain base); the other bases = live bytes. Companion and command merged clean. No other queue line named R8e.

## Proof
- Overlay of 🧰️framework + root manifests (rsync copy, `✏️s` read-only link to live, removed first), live + FX20: `cargo check -p semio-framework-repo-cli` and `--tests` OK. Then + R8f: both OK.
- `cargo test -p semio-framework-repo-scheduler-tests -- tick lost writer store`: 6 pass, including `lost_cause_and_reason_match_the_neutral_fixture`. Lib scheduler tests 3 pass.
- Not run: the full workspace, TS tests of R8f (`lost-cause/🟦️.test.ts` unchanged, chain-dependent on G1n for its base).
- Overlay, target and logs deleted. No live file touched.
