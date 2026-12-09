# Capacity ledger lock race (2026-12-08)

## Cause
The file is `<ledger>/lock/owner`, the one-shot writer token of `LedgerTransaction`. It is published by an atomic rename of a stage directory and unlinked on every normal release by `Writer::drop`. Dead owners are unlinked by `Writer::reclaim_dead`. The file is therefore replaced constantly in normal operation. This is not a format upgrade, GC or idle-gc path.

A waiter that sees an owner file calls `reclaim_dead`, which opens it with `PhysicalLock::open_existing`. `PhysicalLock::verify` fails with `InvalidData` "Original physical lock file required" when the path names a different inode than the opened descriptor. That happens when the owner releases and a new writer publishes a successor between the waiter's open and its verify. `try_acquire` treated only `NotFound` as contention, so the `InvalidData` error aborted the whole `repo capacity run`. This explains both error shapes, since the `Cleanup` variant wraps the same error. A fast release/publish cycle with several writers sharing the ledger (installed launcher, prototype CLI, sidecar) makes it likely.

## Fix
- `PhysicalLock::verify` now returns a typed `Replaced` error when the named file differs from the descriptor (dev/inode). `PhysicalLock::is_replaced(&error)` tests for it. A hard link (nlink != 1) and a non-regular file are still plain `InvalidData` refusals.
- `Writer::reclaim_dead` was split into `reclaim_dead` and `reclaim_opened`. A replaced file, whether seen at open, or at the verify just before unlink, now means contention (`Ok(())`, the waiter retries and verifies the successor). The verify before `remove_file` is what stops a waiter from deleting a successor's token.
- No lock file is replaced that must never be replaced.

Residual: between the final `verify` and `remove_file` a tiny window remains, because POSIX cannot unlink by inode. This is unchanged and not reachable through the observed failure.

## Files
- `🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🦀️.rs` (typed error, `is_replaced`, unix `same_file`, unit test)
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🔒️writer/🦀️.rs`
- `.../🎫️gate/🧪️tests/shared-writer.json` (new `replacedWhileWaiting` data)
- `.../🎫️gate/🧪️tests/🦀️.rs` (replace-while-waiting and hard-link test)
- `.../🎫️gate/🧪️tests/shared-writer.test.ts` (language-agnostic identity oracle; bun is not installed here, so it was NOT run)

## Test results
Verified 2026-12-08 07:55. `repo cargo` was refused by the installed binary's stale contract, so these ran with the pinned toolchain under `repo capacity run` (`claude-native-tests.sh`):
- `semio-framework-physical-lock`: 2/2.
- `semio-framework-capacity-ledger`: 32/32.
- `shared-writer.test.ts` with `SEMIO_TEST_CAPACITY_WRITER` set to the Rust test binary: 3/3, including the live Rust-versus-TypeScript writer exclusion.

The first ledger run failed 31/32 on `locked_roster_matches_neutral_states` (`bad-format`), which is not from this fix:
- Another session's roster change counts a foreign-format row only while its owner process lives.
- The fixture's owner is PID 123, so the result depended on the host.
- The test now gives `bad-format` a living owner (the test process). A new `bad-format-ended` case, whose owner is a reaped child, expects 0 grants.
- `--memory=1500` is refused by the graph planner (needs 2048 MB), so the run used `--memory=2048` with both crates in one invocation: `repo capacity run --memory=2048 -- repo cargo --store=shared --configuration=prototype -- test -p semio-framework-physical-lock -p semio-framework-capacity-ledger`.
- First attempt was admitted but died on another agent's transient duplicate `refuseBuildV1` import in `graph/derived-nodes/closure-kinds/mjs` (not ours, since fixed).
- Retry has waited more than 55 minutes in the capacity queue (host memory saturated), output in `/tmp/claude-1000/s/602229083520/scratchpad/t2.out`.
- The bun TS test could not run (`bun` is not on PATH in this shell).


## Update
After about 68 minutes in the queue the run was admitted, but `repo cargo` refused with "Repository Cargo ingress unavailable: the checkout contract or environment is not admitted". No test executed, so the fix is still unverified. Output: `/tmp/claude-1000/s/602229083520/scratchpad/t2.out`.
