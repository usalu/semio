# `repo capacity run` did not exit after its child finished

## Root cause
- `spawnBlockingStdioV1` (see `capacity-run-nonblocking-pipe.md`) gives the child fresh stdout/stderr pipes and both spawn sites (TS path `host-capacity/⌨️command/🟦️.ts`, physical path `⌨️command/🏃️run/🟦️.ts`) waited for the `close` event. `close` fires only when every holder of the pipe write ends has closed them, not when the direct child exits.
- Any process the child leaves behind that inherited the pipe (a background `cmd &`, a cargo/rustc server, a test-spawned daemon) keeps `close` from firing. The wrapper then stays alive with its grant held although the child finished and the log shows the final `test result`. Before the relay (stdio inherited) the wrapper waited for `exit` only, so this was a regression of the EAGAIN fix.
- The physical path has the same wait on the Bun front door; the Rust worker itself is not involved (it returns when its child exits).
- No heartbeat or interval kept Bun alive; the grant is released when `run` returns, which never happened.

## Fix
- `⌨️command/🌊️relay/🟦️.ts`: new `awaitBlockingStdioExitV1`. It resolves with the direct child's `exit` status once the pipes closed, or once no progress (data read, consumer `drain`) was made for `RELAY_DRAIN_MILLISECONDS_V1` (500 ms) after the exit. A slow consumer therefore still gets everything. It then unpipes and destroys the pipes and prints a bilingual line that a background process still holds the output pipe. `spawnBlockingStdioV1` is unchanged (blocking child stdio, EAGAIN fix intact).
- Both spawn sites use it; the exit-code mapping is unchanged.

## Tests
- `host-capacity/🧪️tests/🌊️blocking-stdio/🟦️.ts`: new "returns the child's exit when an orphaned grandchild holds the pipes" (`sh -c 'sleep 30 & echo done $!; exit 7'`: code 7, under 5 s, output kept, orphan line, pipes destroyed; grandchild killed by its own pid) and "does not report an orphan when the pipes close with the child". The suite has 4 pass (the 2 EAGAIN tests included).

## Verification
- Promoted with `SEMIO_REPO_SEAL=promote`. `repo capacity run --memory=512 --jobs=1 -- sh -c '(sleep 47 &) ; echo done; exit 5' > file 2>&1` now exits 5 after 2 s with the orphan line in the log (before: it waits for the 47 s sleep).
- Only the grandchild this test started was killed; no other process was touched.

## Second Hang: Idle on Socket

### Observation
- `capacity run ... -- repo ./📜️script.ts components describe layout ...` ended its child at 15:15 (the log ends with the `components` `complete` line), yet the wrapper (the `bun --eval ...inflateRawSync...` implementation process) was alive at 15:45: no children, fds 0 `/dev/null`, 1 and 2 the log, fd 4 a unix socket, two kqueues, main thread idle in `kevent64`, SIGTERM ended it with status 0.

### What the fds are
- fd 4 is not a broker or scheduler client. It is the start-report pipe of the sealed trampoline (`🏛️sealed/🚦️trampoline`: `stdio[4]="pipe"`, Bun makes pipes unix sockets on macOS); the implementation writes `ready` into it once (`🏛️sealed/🚪️entry`, `writeSync(ready,"ready\n")`) and never opens a `net` handle. The same fd is present in a healthy wrapper (checked with `lsof` while a nested `components describe` ran), as are the two kqueues and, while the child runs, two more unix sockets (the child's stdout/stderr pipes, destroyed by the relay afterwards). The capacity path (`host-capacity` command, run, relay, gate, scheduler store, warden claim) has no socket client; the scheduler store and the warden claims are file based, every `setInterval` of the grant is `unref`ed and cleared, the warden daemon is spawned detached and `unref`ed. The hypotheses "broker/lease/warden socket kept referenced", "grant-release ack never arrives" and "completion signalled over a socket" therefore do not apply.

### What Bun does
- Measured with the pinned Bun 1.4.2: a process whose top-level `await` never settles stays alive and idle in `kevent64` even with no handle at all (`await new Promise(()=>{})` never exits; Node would end with status 13), and `setTimeout(...).unref()` still fires in that state. A leaked ref'd timer or socket looks identical. The whole implementation runs inside one top-level `await` chain (`--eval` loader, `runDoorV1`, `runBuildDoorMainV1`, `runCapacityCommandV1`), so any single promise of the chain that never settles after the child ended (or any ref'd handle) parks the wrapper exactly as observed.

### Reproduction attempts (none hung)
- `capacity run --memory=256 -- sh -c 'echo hi'` through the single flight: exits.
- `capacity run -- repo --help`, `repo ./📜️script.ts components --help`, `repo capacity status`, `repo capacity run` nested: exit (also with a scheduler job in the environment, which takes the direct path).
- Six concurrent single-flight runs: queued behind other agents' builds, never reached a child.
- `runCapacityCommandV1` in a Bun harness with an isolated gate directory: a 20 s child with continuous output, a child that books a rebuild of the grant (`requestHostRebuildCapacityV1`) and exits with and without releasing it, and the full single flight (`SEMIO_SCHEDULED_JOB` unset): all return and exit by themselves; `process.listenerCount` for SIGINT and SIGTERM is 0 after the run.
- 150 spawns through the relay in Bun (exit and `close` order, signals, 2 MB per stream): always `exit` then `close`, never a stuck promise.
- The real `components describe layout --profile prototype --facet browser` ran 47 minutes (517 native units) and was ended with the hub compile exit 143 and the whole tree gone before it printed `complete`, so the success path of that exact command could not be reproduced here (the host was swapping, 10 GB reserved by other agents).

### Defects found while auditing the path
- The relay's drain after the child's exit was renewed by every byte read or drained, so an orphan that keeps a pipe open and keeps writing (a chatty background process left by a nested command) kept `awaitBlockingStdioExitV1` pending for ever. That is a real never-settling promise of the chain; fixed with an absolute ceiling (`RELAY_DRAIN_CEILING_MILLISECONDS_V1`, 5 s after the exit) next to the progress drain.
- Nothing bounded the time between "the command's status is known" and "the process ends". Whatever keeps the wrapper alive then (a leftover handle, a promise of the scheduler completion, the grant release, a fire-and-forget upgrade or learning step) is invisible and unbounded.

### Fix
- `host-capacity/⌨️command/🌊️relay/🟦️.ts`: ceiling after the exit (above); `awaitBlockingStdioExitV1` takes it as fourth parameter.
- New `host-capacity/⌨️command/🏁️settle/🟦️.ts` (`createCapacitySettleV1`, `CAPACITY_SETTLE_MILLISECONDS_V1` = 60 s): the documented terminal path of `capacity run`. `exited(status)` is reported by both spawn sites the moment the child's status is known, `returned(status)` by `runCapacityCommandV1` when the run returned; the first report starts one `unref`ed timer (it never delays a wrapper that ends by itself), later reports only update status and phase. If the wrapper is still alive when it fires it prints one bilingual line naming the phase it was kept alive after and leaves with the status of its command. It is opt-in through `CapacityCommandContextV1.settle`; only `📜️script.ts` (the real `repo capacity run`) passes it, so in-process callers and tests are never exited.
- `🏗️build/📜️script.ts`: passes `createCapacitySettleV1()` to `runCapacityCommandV1`.
- Limit of this change: the wrapper no longer hangs, but the one handle or promise that kept it alive in the 15:45 observation was not identified (not reproducible here). If the line `[capacity] still alive 60 s after ...` appears, its phase (`the command ended` = stuck between the child's exit and the return, i.e. relay, grant release or scheduler completion; `the run returned` = a handle left behind after the return) tells where to look, and the job of a wrapper that was cut at `the command ended` is completed by the scheduler's heartbeat timeout, not by the wrapper.

### Tests
- `host-capacity/🧪️tests/🌊️blocking-stdio/🟦️.ts` (+ `📜️driver.ts`, now ending by itself instead of `process.exit`, so a leaked handle or unsettled promise hangs it): chatty orphan returns the child's exit at the ceiling; `repo capacity run` over a nested `repo --help` child exits by itself (status 0, output kept, no terminal-path line); with a deliberately leaked handle the wrapper leaves with status 6 after the settle bound with the bilingual line; the settle timer is silent and does not delay a normal wrapper; unit test of the report order (latest status and phase, one exit). 9 pass with `repo test-file`; `🧪️tests/🟦️.ts` (27), `🚪️root-command` (16), `🛑️cancellation` (4), `🔁️preempt-rerun` (3) pass.
