# 🔎️ "Scheduler writer queue, position 1" for over an hour (build 6)

## Verdict
No starvation, no FIFO violation, no long hold. The lines are per-heartbeat noise, not a stuck wait. `repo run semio-hub-stdio-component:component:prototype` (pid 87536, nx 4196) is not blocked on the scheduler lock.

## Evidence (read-only, 2026-12-04 19:05-19:11)
- Lock occupancy sampled at 1 ms for 60 s (scratchpad `holdsample.ts`): 323 holds, p50 3 ms, p99 18 ms, max 33 ms; non-empty queue spans p50 1 ms, p99 35 ms, max 48 ms, max queue length 2. `lsof lock`, `queue/` and `holder.json` are empty in 98 % of samples. Host sample costs 0.3 ms, so first-in-line sampling does not stall the handoff.
- The holders (71314 `run-many`, 87536 build 6, 97909 `repo cargo`) are three running jobs; each ticket heartbeats about every 23 s (`log.ndjson`). Every heartbeat is one short transaction, so "holder pid changes" is simply different tickets' heartbeats following each other.
- "still running after 2310 s" is the outer command's uptime, not the wait time. The wait line is printed by every heartbeat transaction that found someone ahead of it, even if that lasted 2 ms, and the holder named is the stale record of whoever held it a moment ago ("record age 0s").
- FIFO is structurally sound: only queue position 1 may call `tryLock`, entries are ordered by `<ms>-<pid>-<n>` name, every acquirer (TS store, Rust writer) joins the queue first. No code path takes the flock outside `acquire`/`wait_turn`. A multi-hour `run-many` does not hold the slot: `transact` releases in `finally` before `afterCommit`; nothing keeps the lock across execution.

## Defects found
1. Progress was reported immediately on the first loop turn (`lastPosition` start value differs from any position), so every ms-long contention printed a "Waiting" line; four tickets heartbeating produce a continuous stream that looks like an hour-long wait.
2. The line named only pid and `heartbeat`, not what the holder is running.

## Fix (TS and Rust, schema first)
- Report a wait only after `lockProgressMs` (1000 ms) in the queue, then on position change or every `lockProgressMs`: `💾️store/🟦️.ts` (`joined`), `🔒️writer/🚦️queue/🦀️.rs` (`joined`, `grace`).
- Holder record and queue entries gain `command` (arguments after the script, bounded by `commandWords` 4 and `commandLength` 80 from `StoreProtocol`): `🚦️queue/🟦️.ts` (`ownCommandV1`, `LockHolderV1`, `decideLockV1` values), Rust `Holder`/`COMMAND`/`write_holder`, `⌨️command/🦀️.rs` value lists. Texts `lockWaiting`, `lockReclaimed`, `lockHolderSilent` (en + de) now read "(heartbeat, running repo run ...)" / "(heartbeat, führt repo run ... aus)".
- Fixture `🧪️tests/🔒️lock-queue/🔣️.json` and its schema carry `command`; new TS test "a wait shorter than the progress grace is silent and a longer one names the holder command"; pause and queue tests updated for the new field.

## Build 6
It does not need a restart for the scheduler: it is not waiting on the lock. The running process loaded the old text, so it keeps printing the noise until it ends. Its real state: nx executors 51316/66846 sit at 0 % CPU for 30+ min under cargo "native owner-command" (52030) and a rust plugin-describe build (67744), with `semio-build-scheduler rustc` wrappers (23336, 69373, 26146) at 0 % CPU for 5-16 min. The stall is in those rustc/cargo tasks, not in the writer queue. Rust tests are unverified (graph service headroom failure noted earlier).

## Tests
`repo test-file` on `🧪️tests/🔒️lock-queue/🟦️.test.ts`: 1 passed, 0 failed (10 tests incl. the new grace test). Rust: unverified (existing graph-service headroom failure), fixture test in `🔒️writer/🚦️queue/🦀️.rs` updated for `command`.
