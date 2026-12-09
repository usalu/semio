# Scheduler "lost the job runner" after about 50 minutes (2026-12-07)

## What emits the message
`error.lost` ("scheduler lost the job runner; resubmit") is thrown by `runScheduledV1` in `🗓️scheduler/🎟️ticket/🟦️.ts` when the ticket of the caller is no longer the running runner of its job (status `unknown`, or `row.status!=="running"` in the heartbeat loop). The scheduler tick (`decideTickV1`, `🗓️scheduler/🟦️.ts`) emits a `lost` event for a live ticket whose silence passed its bound.

## Evidence (`~/Library/Caches/semio/scheduler/log.ndjson`, `state.json`; `~/Library/Caches/semio/host-capacity/warden/`)
- Job a1c3adac (agent norm-maintenance, runner pid 44236, start 07:47:34): last heartbeat 07:50:35, then no sign of life.
- Warden receipts `pauses/44236.json`, `44193.json`: suspended 07:50:41.136, resumed 08:43:28.668.
- Warden alarm: `resume overdue` for 44236 at 08:43:27, i.e. 3167 s after the suspend, where `suspendHardMaximumSeconds` is 1800 s.
- Scheduler log: `lost` for a1c3adac at 08:43:28.271 with `pauseEvidence: "not-stopped"`; two more healthy tickets (94f9ed79, debf8958) `lost` at 08:43:40 with `unavailable`. About 53 minutes after the last heartbeat. The runner never compiled anything.
- The `finished` list shows many earlier `runner-lost` rows with `warden-pause:*` reasons, so this recurs.
- The coordinator reports that the whole host stood still from about 07:43Z for about 51 minutes (system sleep). That matches: the warden suspended the runner at 07:50:41 and the first tick after the wake at 08:43:27 saw wall-clock `suspendedSeconds` of 3167 and woke it "overdue"; the scheduler's first tick after the wake saw every ticket silent for 53 minutes.

## Root causes
1. Sleep (wall-clock jump) was treated as silence. Every runner stalls at once, heartbeats stop, and on wake the first tick measured `at - lastSeen` on the wall clock, found 53 minutes, and (the pause credit not matching, evidence `not-stopped` / `unavailable`) declared healthy runners lost. Pid-alive plus a heartbeat resuming after the wake was never considered.
2. Warden hole: a subject suspended past `suspendHardMaximumSeconds` that is killable (`kills`) while the host may not cancel (`mayCancel` false: available above guard, no swap churn, pressure below critical) got a `limit` cancel planned, which the final `!mayCancel` filter then deleted, and the stuck wake only ran for `!kills` subjects. Result: neither cancelled nor resumed, stopped indefinitely (reproduced with a decision probe: `actions: []` for a 3167 s suspension).

## Fix
Scheduler (sleep-aware liveness, TypeScript plus Rust twin):
- `SchedulerHostV1.awakeSinceMs`; `decideTickV1` measures silence from `max(lastSeen, awakeSinceMs)` (also for the pause credit). A runner whose pid lives and heartbeats after the wake is healthy; one gone or silent after the wake is still lost within the normal bound (dead owner grace 5 s, heartbeat timeout 90 s, load-scaled bound for live pids). Detection stays quick.
- `hostAwakeSinceV1` (`💾️store/🟦️.ts`): detects a sleep portably as a wall-clock jump over the slowest of two clocks, the monotonic clock of the process (stands still asleep on macOS and Linux, devcontainers included) and the OS uptime counter (`os.uptime()`, `GetTickCount64` on Windows, stands still asleep there); a platform that counts one through the sleep still stops the other. Drift threshold `sleepDriftMs` 5000 (far above the 1 s uptime resolution), new in `StoreProtocol`. A host whose every clock counts through sleep shows no wake (its runners heartbeat after it anyway). It writes the wake instant atomically to `awake.json` in the scheduler directory (new `awake` in `StoreProtocol`) so a process started after the wake learns it; wired into the store host.
- Rust: `⏱️tick/🦀️.rs` `apply` takes `awake`; `🔒️writer/🦀️.rs` reads `awake.json`.

Warden:
- `🛡️warden/🟦️.ts`: the stuck `limit` cancel is only planned when cancelling is allowed (`mayCancel`), and a stuck subject is woken when it is not killable or cancelling is not allowed. Python oracle `🧪️tests/🐍️.py` updated the same way.
- Note, not changed: the warden counts `suspendedSeconds` by the wall clock, so a sleep makes every suspension look overdue on wake. The resume is harmless; a monotonic count would be cleaner.

## Files
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🟦️.ts`
- `…/🗓️scheduler/💾️store/🟦️.ts`, `…/🧬️schema/🔣️.json`
- `…/🗓️scheduler/⏱️tick/🦀️.rs`, `…/🔒️writer/🦀️.rs`
- `…/🗓️scheduler/🎟️ticket/🟦️.ts` (`forgetRunnerIdentityV1`)
- tests: `…/🧪️tests/🫀️silent-alive/{🐍️.py,🔣️.json,🔣️schema.json,🟦️.test.ts}`, `…/🧪️tests/⏱️tick/🦀️.rs`, new `…/🧪️tests/💤️sleep/{🔣️.json,🐍️.py,🟦️.test.ts}` (shared sleep scenarios: macOS/Linux, Windows, threshold, quantisation, no-signal host; TS equals the Python model), `…/🧪️tests/⏸️pause/🪪️identity.test.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts`, `…/🧪️tests/🐍️.py`, `…/🧪️tests/🧫️fixtures/🔣️.json` (new stuck case; one existing case renamed and its expectation regenerated by the oracle: it said "cancelled" but encoded no action)

## Tests
- Warden: `bun test …/🛡️warden/🧪️tests/🟦️.ts`: 82 pass, 0 fail; Python oracle `--check` ok.
- Whole scheduler suite in one bun process (`bun test …/🗓️scheduler/🧪️tests`): 68 pass, 0 fail. This includes the silent-alive shared scenarios with the new wake cases, the 53 minute sleep test and the new sleep scenarios. The earlier cross-file failure of `⏸️pause/🪪️identity.test.ts` was the module-level cached process start time of the ticket module; `forgetRunnerIdentityV1` clears it and the test calls it first.
- Rust twin: `repo test-rust -- semio-framework-repo-scheduler-tests::tick::owner_liveness_matches_shared_scenarios` waited in the capacity queue and was then refused before the compiler, not by my code: "Rust crate semio-framework-repo-schema-parsers exceeds its source boundary before the compiler: 14 of 32 files, 265149 of 262144 bytes" (crate `🎛️commands/🧬️schema/🪞️parser-projection`, files untouched since Dec 6 21:58; the same crate named in the original failing stage check). The scheduler tests crate depends on it, so the Rust twin could not compile. I did not split a foreign crate or raise its limit (concurrent edits, and the limit is a guard). The Rust edits (`⏱️tick/🦀️.rs` new `awake` argument, `🔒️writer/🦀️.rs` `awake_since`, the test call sites) are reviewed by reading only: every `tick::apply` call site is updated. Open item: bring `schema-parsers` under 262144 bytes, then run the command above.
