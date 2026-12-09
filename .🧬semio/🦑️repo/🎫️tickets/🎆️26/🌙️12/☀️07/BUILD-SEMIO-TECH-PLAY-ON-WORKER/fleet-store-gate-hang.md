# Fleet store gate hang on macOS workers

## Symptom

`repo run @semio-tech/semio-tech-play:build` (executionSource snapshot) prints "Capturing a consistent source snapshot" and hangs for an hour; `sample` shows the bun main thread in `__openat_nocancel`, 0 % CPU, no gate message. `repo run repo-mcp:install` prints the gate message and goes on. `/Volumes/semio-store` held every open (`stat` returns, `ls`/`cat` block, killable by SIGALRM).

## Root cause

The gate itself never blocks: its probe runs in a worker thread with a deadline, `open()` is synchronous but only answers `true` after an own probe ended `ok`. The hole was the verdict shared between processes (`🗝️shared-verdict`, `$TMPDIR/semio-store-verdict/_Volumes_semio_store.json`, adopted for 5 s):

- Another process (the remote-execution sidecar family: agent, pool, ready and their children, parents launchd) wrote `access: ok` for `/Volumes/semio-store` every ~15 s (verdict renewal at half of 30 s) while the store was blocked for the processes of the shell and service host.
- A door, slice worker or test-file process that settled within 5 s of such a write adopted the foreign `ok` and never probed itself, so `open()` was `true` for 30 s. `journalReadV1` (snapshot advance), `fleetOriginsV1` and the others then ran `readdirSync`/`openSync` on the store on the main thread: blocked for ever.
- A process that settled in the other 2/3 of the time probed itself, got `waiting-for-consent` and printed the gate message. That is why the same command hung on one run and not on the next, and why a hanging door printed no "store is skipped" line.
- Why the identities differ: macOS holds opens of a network volume per responsible process until consent is answered, so an `ok` of a neighbour proves nothing for the asking process.
- Evidence: the verdict file said `ok` (age 7 s) while own probes from two different bun binaries said `waiting-for-consent`; `.tmp` staging files of the writer showed pids 81656/81677/81679/91407 (sidecar agent tree); `sample` of the door loader of a `repo test-file` run (pid 17260) had 1532 of ~1.5k samples in `__openat_nocancel`; the slice pool worker and the host printed "1 of 1 pool slots occupied" behind such a blocked worker.

Second weakness: the slice worker called `storeGateV1.settle(process.env.SEMIO_FLEET_STORE_ROOT)`, but that variable is not set in the worker (the store comes from `.cache/f/machine.json`), so it settled `undefined` and never warmed the real store before `fleetOriginsV1` asked `open()` (which then answered `false` only because it was still `unknown`).

## Audit of the access paths

Every synchronous touch found asks `storeGateV1.open()`/`requireStoreOpenV1` first: `change-journal` (`journalReadV1`, `journalFindEditorV1`, `journalMachineV1`), `file-claims`, `edit-health` (`readEditHealthV1` settles), `remote-exchange` `fleetOriginsV1`, `rust-change/guard`, `unit-cache/preflight`, `fleet-fetch` (`fleetFetchSettleV1`), metrics collector. Remaining async reads of the store (`fs/promises` in `remote-cache/fleet`, `topology/addresses`, `access`) run in the thread pool and are bounded by timeouts; they cannot freeze a main thread.

## Fix

- `🔨️modules/📁️filesystem/🔌️store-gate/🗝️shared-verdict/🟦️.ts` and `🦀️.rs`: `sharedVerdictAdoptableV1` / `adoptable` adopt a neighbour's verdict only if it is a refusal (never `ok`); `ok` must be proven by the process's own bounded probe. Refusals are still shared for 5 s, so a blocked store still costs one probe per machine for negatives.
- `🏡️resident/🏗️composition/🌐️host/👷️slice-pool/👷️worker.ts`: settles the gate through `journalSettleV1(workerData.root, process.env)` (store of `machine.json` or the variable) instead of the unset variable.
- Probe unchanged on purpose: it already runs on a worker thread, is bounded by the policy deadline (5 s), is shared by concurrent callers and cannot retain the process (FIFO oracle test `🔌️probe/🧪️tests`).

## Tests

- `🗝️shared-verdict/🧪️tests/🔣️.json`, `🟦️.ts`, `🐍️.py`: `ok` is never adopted, refusals are; new test "an ok of another process is never adopted: the process probes the store itself" (neighbour gate with a blocked probe ends `waiting-for-consent`, `open` is `false`, two probes happened).
- Rust twin reads the same fixture (`shared_verdict_matches_the_neutral_cases`).
- `🧪️tests/🟦️.ts` (gate), `🔌️probe/🧪️tests/🟦️.ts` (non-blocking probe incl. FIFO oracle), slice-pool dispatch test (order of the settle call) pass.

## Verification

See the section below.

### Verification result

- `repo test-file` on the shared-verdict, gate and probe tests and the slice-pool dispatch test: all pass (13, 10, 6, 3).
- `repo run @semio-tech/semio-tech-play:build` with the fix passed "Capturing a consistent source snapshot" and went on to "Cloning 187163 source snapshot entries" (the clone and the build were then stopped by hand because the 16 GB host was short of memory).
- The store started answering again during the session (someone answered the prompt), so the blocked state could not be reproduced live any more; the guarantee is proven by the unit test with a neighbour `ok` plus a blocked own probe, and by the FIFO oracle for the probe.
- The Rust twin test (`repo test-rust semio_framework_store_gate::shared_verdict::tests::...`) was queued behind memory capacity at the end of the session; the Rust change is the one-line twin of the TypeScript change and shares the fixture.
- Running resident services keep the old module until they restart; new door processes load the fix at once.
