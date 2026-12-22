# Unit-memory growth lost on `repo cargo` reruns (2026-12-22)

Paths: `S` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session`, `G` = `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate`, `N` = `…/📚️library/🏃️process/🦀️cargo/🛤️native`. Line numbers are those before the fix unless stated.

## Cause (proven from code and log)

The hypothesis holds, and the long-lived thing is the in-process compiler broker, not the environment or a cache.

1. `S/../🦀️.rs:278-280` installs one `Launch` (`launch.install()`) and then `drive_with_owned` loops over all reruns inside it (`S/🪝️hooks/🦀️.rs:428-446`).
2. Every rerun attaches that same `Launch` to the new Cargo child. `S/🛡️scheduler/🦀️.rs:14-15` started a broker only `if broker.is_none()`; it was dropped only in `finish_with` (`S/🦀️.rs:625`).
3. The broker fixes its grant at start (`S/🦀️.rs:803`): `parent_allowance_bytes` from the first attach, and `growth: growth_of(child)`, whose port copies the first child's `SEMIO_HOST_CAPACITY_GRANT` and plan into the client and every worker it starts (`N/🌱️growth/🛤️port/🦀️.rs:127-134`).
4. From run 2 on, the worker borrows the retired first grant and fails at `G/📜️receipt/🤝️borrow/🦀️.rs:93` (exit 2). `Client::acquire` treated that exit as transient and retried until the wait ended.

Log `🗑️generated/native-check-1222b.log`:

- The line printed only at broker start (`… job tokens, memory broker budget …`) appears once, at line 19 (run 1). The other "job tokens" lines are the token grower. So runs 2-5 started no broker.
- Runs 2-5 report `its memory grant is 19 MB` only, although run 2 was admitted with 3825 MB (run 1: 2499 MB). The rerun's allowance was ignored as well as its grant id.

## Fix

- A broker now serves one booking, `(parent grant id of the child, memory allowance)`. `scheduler::prepare` takes that key; a managed attach under another key drops the old broker (which releases its bookings) and starts a new one (`S/🛡️scheduler/🦀️.rs`, `S/🦀️.rs`). The same key keeps the broker, so the two phases of the release transaction and their growth handoff are unchanged. A handoff could never cross grants anyway (`ParentBook::accepts` compares the grant id).
- Windows: the pipe name gets a nonce, because a replacement broker could otherwise collide with a lingering instance (`FILE_FLAG_FIRST_PIPE_INSTANCE`).
- A lost parent now fails at once: after a failed worker, `Client::acquire` checks the parent's grant row; if it is not found it says so in EN and DE and returns `Refusal::Authentication` instead of retrying (`G/🌱️growth-client/🦀️.rs`, wired with `with_parent_ledger` in `N/🌱️growth/🛤️port/🦀️.rs`). No protocol change.

## TypeScript twin

No TS change. The TS rerun (`…/🎟️admission/🔁️tempfail/🟦️.ts`) runs the whole production again, the TS growth port reads the grant from the environment on each `acquire`, and `holdPhysicalGrowthV1` starts one worker without retrying. This is from reading the code; I did not trace every TS broker construction.

## Tests

- `S/🧪️tests/scheduler.json` replaces `scheduler.tsv`, with three rerun cases added; read by the Rust law in `S/🛡️scheduler/🦀️.rs` and by the TS reference `S/🧪️tests/🛡️scheduler.test.ts`.
- `G/🌱️growth-client/🧪️tests/lost-parent.json`; Rust test `a_parent_grant_that_left_the_ledger_is_refused_without_a_retry` (unix) and TS reference `🟦️.test.ts` beside it.

Run: the two TS files, 2 pass, 0 fail. They check the vectors against an independent statement of the rule, not against the Rust code.

## Unverified

- No Rust was compiled or run (no cargo, rustc or `repo cargo`): neither the edits nor the Rust tests. They were written test and fix together, so no test was seen failing first.
- No end-to-end rerun; Windows pipe behaviour is untested.
- The small broker allowance (19 MB of 2499 MB) is examined in the last section.
- The retained path's `CheckedSupplement` client has no ledger directory, so it still retries a failed worker; its broker is replaced on a new grant like any other.

## Binaries to rebuild

The `repo` executable (CLI with `repo cargo`, the broker and the growth client) must be rebuilt and reinstalled, after the running native build ends. The growth worker and the compiler wrapper are started from the current executable. A `repo cargo` already running keeps the old code and will keep looping; stop it and start it again after the reinstall.

## Why the broker allowance is 19 MB (follow-up, no change made)

### It is intended

`repo cargo` sizes the grant as an offloaded build when the fleet probe reports free slots: the booking is the orchestrator (1024 MB) plus 112 MB of wrapper for every job, and the compiler broker gets only what is left above those (`🏗️build/🌡️host-capacity/⌨️command/🏃️run/🦀️.rs:552-554`):

`compiler = max(1, reserved - 1024 - jobs x 112)`, with `jobs = min(asked, (reserved - 1024) / 112)` (`🦀️cargo-grant/🦀️.rs`, `offload_jobs`).

| Admitted | Jobs | Left for compilers | Log |
|---|---|---|---|
| 2499 MB | 13 | 19 MB | 1222b line 18-19 |
| 2811 MB | 15 | 107 MB | 1222c1 line 9-10 |

Both match the job-token count and the reported allowance exactly. A shrunk grant is filled with wrappers, so the remainder is always below 112 MB unless the grant covers every asked job.

The rule is written down, not an accident: `Policy.offload.reasoning` in `🦀️cargo-grant/🧬️schema/🔣️.json`, and ticket `26/12/17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/cargo-grant-offload.md` section 2.4, whose measurement table records "broker allowance for local units: 0.1 GiB (the rest above orchestrator and wrappers); local units grow the grant through `cargo-growth`".

It is also safe: the orchestrator and wrapper memory is booked once, and every local unit books its own `cargo-growth` hold, which respects the floor. Giving compilers more of the same reservation would book that memory twice.

### What it costs, and why I did not change it

The policy treats a local compile as the exception. It is not always one: run 1 of 1222b made 148 growth requests for 411 `Compiling`/`Checking` lines, 1222c1 (still partial) 18 for 396. The logs do not show how many units the fleet took.

No single correct value follows from the code. Each alternative is a change of policy:

1. Book `local_slots x unit megabytes` beside the wrappers, then derive the jobs from the rest. Fewer jobs for the fleet, and a larger grant to wait for.
2. Apply the offload formula only to a grant that covers every asked job, and use the local formula for a shrunk one. A starved host then loses fleet width.
3. Keep the policy and make growth cheaper (hold booked memory between units instead of one worker per unit).

This is for the owner of the offload policy to decide.

Operator override, not tried: `SEMIO_OFFLOAD_FLEET_SLOTS=0` skips the probe (`🛤️session/🛰️fleet-grant/🦀️.rs`, `export`) and `offload_grant` ignores zero slots, so the local formula applies and the broker gets the whole reservation.

### Twins

The grant and job rules are equal in Rust and TypeScript (shared vectors). The allowance differs in mechanism: the native broker does not measure non-compiler memory (`Account::non_compiler_bytes` returns 0), so Rust subtracts the booked orchestrator and wrappers up front; the TypeScript broker takes the whole live reservation (`parentCompilerMemoryAllowanceBytesV1`) and subtracts the non-compiler memory it measures. I did not check whether a TypeScript broker ever runs under an offloaded grant.
