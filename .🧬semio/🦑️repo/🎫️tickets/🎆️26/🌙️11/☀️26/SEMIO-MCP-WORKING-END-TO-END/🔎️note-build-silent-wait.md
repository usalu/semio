# Silent 3-hour wait of `repo run semio-hub-note-component:component:prototype` (gw-component-build14)

## Verdict

The stuck await was not the component pass and not the run-alone wait. The descriptor-emitter build (`os-plugin-describe-rs:build`, pid 95483) never settled the `status` promise of its Cargo child, because the `close` handler threw.

## Evidence

- `repo leases status`: pid 95483 held the cargo custody lease with the last published activity `cargo:artifact-plan:{"bytes":6734262,"units":598}`, "silent" since the lease was taken (the counter rose 90 s to 110 s between two calls). Nothing after the Cargo start had published, and the leases showed no waiter for 95483.
- `lsof`: no Cargo child pipe was open any more; the diagnostics log fd (`cargo-artifacts-lh4Ixu.log`) was still open, so `captureCargoArtifacts` never got past `await status` (`closeSync(diagnosticsLog)` comes after it).
- `sample`: main thread in `kevent` (empty event loop), all workers parked; the process was waiting for a promise nothing could resolve.
- SIGTERM (allowed): the process printed "SIGTERM did not end this process within 10 s: it exits now" after 10 s and ended with status 143. The run log, line 13316 (about 170 s into the Cargo build, long before the "Finished" line): `ReferenceError: diagnostics is not defined` at `native-build/🟦️.ts:1296` inside `child.once("close", ...)`. `status=new Promise(accept=>{... child.once("close",(code,signal)=>{exitCode=code;diagnostics.processExit(code,signal);accept(code??1);}) ...})`: `diagnostics` was declared later in a nested block, the handler threw before `accept`, Bun printed the uncaught error and kept running, and `await status` waited for ever.
- The only output left was the generic "still running after N s" heartbeat (`startNativeProgress`), which names the label but not what is awaited. That is why it looked silent, not nx buffering: the heartbeat lines were printed all along.

## What was wrong with the run-alone theory

`runPassesInJobSlotsV1` (`component-pass/🧵️job-slots/🟦️.ts`) decides "alone" only from its own counters (`localHeld===0&&running.size===0`): the passes of the same build. It never looks at other processes of the host, so catalog generation, slice workers or another session cannot block it. It was also not reached: the build never got past the prerequisite.

## Root-cause fix (already in HEAD ee3a328d0bc5, 19:25)

`native-build/🟦️.ts`: `diagnostics` declared before `status`, and the close handler is `try{diagnostics?.processExit(...)}catch{record}finally{accept(code??1)}`; the failure is rethrown after the real status is known. Test `native-build/🧪️tests/close.test.ts` + `close.json` (code, signal, projection throws): the status always settles. I re-ran it: 1 pass.

## Changes made here (the run-alone wait, hardening against the same class)

`component-pass/🧵️job-slots/🟦️.ts`, `🧬️schema/🔣️.json`:
- Bounded: an alone pass that waits for the running passes of its build starts anyway after `Policy.aloneWaitMilliseconds` (600000 ms), reserving `min(required, remaining grant)` under the warden; reported as `alone` with the new reason `local-alone-bound`.
- Visible: while it waits it reports `waiting` with the new reason `local-alone-wait` at once and then every `progressMilliseconds` (60 s), in English and German ("other programs on this machine do not delay it").
- No starvation: a later pass is not attempted while a requeued pass is in the alone state; later pending passes already queue behind the head of the queue.
- The `alone` event now reports the real running count, and no misleading `started` line is printed for it.

## Tests

`component-pass/🧵️job-slots/🧪️tests/🧍️alone-queue/`: `🧫️fixtures/🔣️.json` (language-agnostic cases), `🐍️oracle/🐍️.py` (independent start-time law), `🟦️.ts`:
- alone pass starts when its own pass ends while unrelated host load (warn pressure, 100 MB free) continues;
- alone pass starts at 600000 ms when its own pass never ends;
- a later pass queues behind the alone pass and starts when it ends;
- nothing else runs: starts at 0 whatever the machine does;
- the waiting and bound texts exist in both languages.
Run with the bundled bun: 5 pass. All other job-slots suites (`🟦️`, fleet, growth, parent-grant, parent, broker-growth, finals, local, plan): green.

## Not done (follow-up)

- A heartbeat that names the awaited phase (`await status` after Cargo exit) for `[artifact-rust:...:build]`; today it only says "still running". A one-line bilingual notice when the Cargo child has exited but `close` has not arrived within about 30 s would have shown this hang in half a minute.
- Uncaught exceptions inside event handlers of a `Promise` executor do not fail the owning operation in Bun; a law test that scans `new Promise(` executors for handlers that call `accept` after a throwing call would catch the class.

## Processes

95483 was ended with SIGTERM (it exited by its own 10 s rule); 95408 and 94371 ended with it. Nothing else was killed.
