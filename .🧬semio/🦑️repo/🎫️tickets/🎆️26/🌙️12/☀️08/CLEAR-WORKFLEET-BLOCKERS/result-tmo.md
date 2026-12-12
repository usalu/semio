# Lane TMO: compile-health 2400 s timeouts

## Diagnosis
- Rows `(cargo) [tests]` (wfc workspace, since TG1b) and `(cargo) [wasm]` (root workspace, since RX1d) are the fault row of ONE job (<= 24 crates, `groupCrates`), not of the whole workspace. Jobs already partition per workspace and family (827 planned).
- Cause: `healthRoundV1` ran `repo cargo ...` through `brokenRunCheckV1` with a single wall-clock timer of `schedule.jobTimeoutSeconds` (2400 s) armed at spawn. That wall time includes the capacity queue (`[capacity] waiting Ns ...`, priority 19 background job on a host with load ~28 on 10 cores) and cargo build-dir/package-cache lock waits (`Blocking waiting for file lock on ...`), which are driven by peers, not by the job. The yield watch also restarts jobs, so a starved background job never accumulates compile time.
- The job's compile and wait split was never recorded (the fault text was the same for all causes). Real per-job seconds are not in the readable board (timeouts store -1); I could not measure a full wfc/root-wasm job narrowly (host loaded, would take > 40 min); the measurement below is on the clock itself.

## Done
- `💥️broken/🏃️sweep/🟦️.ts`: `brokenRunCheckV1` accepts `waitMilliseconds` and `report`. With a wait budget, `timeoutMilliseconds` counts only time the child computes; time between a `[capacity] waiting` / `Blocking waiting for file lock` line and the next `[capacity] admitted` / `Compiling|Checking|Fresh|Finished|...` line is accounted as queued. Wall ceiling = compile limit + wait limit, so a job stuck in a queue still ends. New exported `brokenWaitLineV1`. Without `waitMilliseconds` behaviour is unchanged (the broken sweep).
- `🏥️compile-health/🔣️.json`: new `schedule.jobWaitSeconds` = 7200.
- `🏥️compile-health/🏃️round/🟦️.ts`: the round passes the wait budget and report; new `healthTimeoutFaultV1`: fault now reads "did not finish in 2400 s of compiling (waited N s ...)" or "did not get going: waited N s ... compiled only M s of 2400 s", so the board distinguishes real compile time from queueing.
- New test `🏥️compile-health/🧪️tests/⏱️wait-clock/🟦️.ts` (6 tests, shell-child oracle).

## Verified by
- `repo test-file .../⏱️wait-clock/🟦️.ts`: 6 pass, 0 fail (queued 1.8+ s does not count against a 1.2 s limit; no wait budget keeps wall semantics; compile past limit is stopped; queue-stuck stopped at wait budget). Existing `🏥️compile-health/🧪️tests/🟦️.ts` in the foreground: 9 pass, 0 fail (snapshot ff38fcdfcd2f, run 20261211T121038215Z-37341-ckp42c); no failure caused by this change. Both suites were also re-run after dropping the lease-row wait rule (cargo/capacity lines only).

## Not done
- No full real wfc/root-wasm job run (exceeds the narrow-run rule on a load-28 host). A timed-out job still discards its partial cargo JSON; per-crate rows would need job splitting below `groupCrates` (24) if jobs still exceed 2400 s of pure compile; the new fault text will show that after the next round.
- INSTALL REQUEST (TMO): native repo binary/daemon not involved; health sidecar role is TypeScript loaded from source, restart of the `health` sidecar needed to pick it up.
