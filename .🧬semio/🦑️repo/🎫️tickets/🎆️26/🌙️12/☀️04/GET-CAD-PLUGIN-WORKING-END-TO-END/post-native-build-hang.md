# Post-native-build hang of the authenticated CAD acceptance (PID 48438)

Status: root cause NOT pinned. The stall is localised to one stretch of code by live evidence; no code was changed, because no failing test could honestly be written for an unpinned await. Candidates are ranked below.

## Live evidence (read-only, nothing killed)

- Native build finished 05:14:03 (report.md and `q/ra0982…/{index,receipt}.json` written 05:13:49). Last log line is the `[native-build] … 0 failure(s) in 2350 s; report …` summary (hub.txt line 98551). Nothing was written under `.cache/b/{r,p}/m` since.
- `sample` of 48438 (2 s): main thread, all Bun pool threads, the Worker (heartbeat) and the HTTP client thread are parked in `kevent64` / `cvwait`. No JavaScript is running, no timer chain other than heartbeats, no child process (only the reaper 48447 and the headroom lease child 58755), no TCP sockets. So the process awaits one or more promises that nothing will ever settle.
- The Rust headroom lease child 58755 (`repo cache cargo-unit-hashes-lease`) is in `read(stdin)` of the post-admission loop in `…/🗑️unit-hashes/🎟️lease/🦀️.rs`: it was admitted at 04:34:49 (the start of the native build) and waits for `uncontended` or `release`. The TS side only sends `release` in the `finally` of `withAgentLaneV1` (`⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🧱️component/🟦️.ts`), i.e. after the whole lane body (the complete `runNativeBuildDriverV1` including its `consume`). That is consistent with the hang being inside the body, not in the lease protocol (`admitNativeLeaseV1` is sound: every wait ends in `closed`/`refused`/`admitted`).
- `repo leases status` rows of process 48438, by age, are the decisive evidence. The newest row is 5748 s old, which is the start of the native build (build 2350 s + 3300 s idle). So since the build ended the process has acquired no lease at all and holds all of: `semio.compiler.cpu/v1/0..2`, `semio.compiler.host-capacity/v1`, `repo:compiler-writer`, the cargo build/store/custody leases (`cargo-custody`, `cargo-coordination`), `cargo:configuration-view:29/47/53`, `cargo:registry`, `artifact:…/p/m/browser/release/tools/descriptor-emitter/darwin`, `artifact:…/r/m/published/c6e2…/release`, three `artifact-scratch-private`. No `artifact:` lease for `…/browser/release/component-models/…` and no second `native-fixed-image:…/b/p` row exists, although `withComponentModelV1` → `withRepositoryCacheStoreV1("products")` → `withRepositoryArtifactV1` would add both as its first act, and a re-acquisition does add a row (`b/r` appears three times).
- Therefore the process is NOT yet in the consumer of the build (`options.consume` of `produceFreshComponentV1` in `🖨️describe/🏭️fresh-component/🟦️.ts`, run by the thunk of `withCompilerCapacityConsumptionV1`). It is still inside the compiler CPU capacity scope: the cpu leases are released only when `runFrame` of `withCompilerCapacityScopeV1` returns, which is before `consumeCompleted()` runs. The `leases status` "0 waiting" and the absence of any activity line also rule out a lease-queue wait.
- Lease activity label `compilation-retention:copy … progressing` on the three scratch leases is stale (last published activity, not a live copy), as already noted in `hub-retention-finalization.md`.
- No `mount`/`lsof` verification commands appear after the summary, and disk is not the limit (30 GiB free, 85 % used).

## Where it can park (all after the summary line, before `consume`)

Order of the remaining awaits, from `component-pass/🟦️.ts` (`executePasses` → thunk) outward:

1. `planContinuations.start(...)` → `ready` (`📥️inputs/🤲️continuations`), then `return completed`.
2. `withComponentModelPublicationV1` drain: `while(scope.pending.size) await …` and then `await options.storage.recheck()` (`🔌️plugin/📦️model/🟦️.ts`).
3. `withCompilerWorkspaceSharedWriteV1` → `withCompilerWorkspaceBorrowV1` → `withRetainedOperationV1`: the frame drains `accepted.pending`, then `await verify()` = `storage.recheck()` (`⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/🟦️.ts`, `🪢️lifetime/🟦️.ts`).
4. `runFrame` of the capacity scope: `while(frame.pending.size) await …` (children of the CPU frame, `🏗️build/🎟️capacity/🪆️scope/🟦️.ts`).

## Ranked candidates

1. `storage.recheck()` queued in `heldReservationV1.operate` (`🏗️native-build/💾️storage/🟦️.ts` line ~147). When `source.pending.size >= cleanupProtocol.maximumPending` (32) the call is parked in `waiting` and is released only by `pump()`, which runs only when another pending operation settles. If every pending slot is held by an operation that itself waits for the parked recheck (or for the scope that is waiting for it), the queue never drains: no CPU, no child, no lease wait, leases and capacity held for good. Items 2 and 3 above both end in exactly such a `recheck()`. This candidate is the only one found where an await has no error path, no progress output and no cancellation (`waiting` entries do not observe `control.signal`).
2. A single-flight image roster capture that never settles (`📡️roster/🟦️.ts`: `running`/`queued`). A later `observe` joins `prior` forever; the capture has no deadline of its own beyond its owned command, so a lost child exit event would park every later recheck. No child exists now, so the capture would have to have been abandoned earlier.
3. A retained-operation frame whose child is gated by the input continuations (`CargoInputContinuationTransactionV1` waits for `close()`, which only happens after the thunk). Ruled out as far as code shows: cargo input owners use `options.control`, an ancestor of the capacity scope, and only the capacity module and the unit-cache compiler use `withRetainedOperationV1`. It stays a candidate only for a path not read.

## Why no fix was made

A fix must be test-first against the precise await. Candidate 1 can be tested in isolation (a reservation with 32 pending operations whose bodies each await `reservation.recheck()`), but I could not establish that this is what 48438 is parked in, and changing `operate` blindly would alter storage custody semantics. The honest minimum that would settle it without killing the process is a JS-level snapshot of the pending operation set, which the process cannot give from outside (Bun has no signal-triggered inspector and was started without `--inspect`).

## Recommended next steps

- Next run: start the acceptance with `BUN_INSPECT` (or `bun --inspect=…`) so a pause shows the awaiting async stack, or add a durable owner-stage log around the four awaits above.
- Add, as a bilingual diagnostic with progress, a bound on `waiting` in `operate` that refuses with a typed en/de message when no pending operation settles within the declared stall bound, and make `waiting` entries cancellable on `control.signal`. Write the failing JSON-driven test first (cases in `🔣️.json`, independent Python oracle, 33 concurrent nested rechecks) and only then change `operate`.
- Keep PID 48438 alive until one of the above is available; its state is stable and fully idle.

## Fix implemented (coordinator request)

- Candidate 1: `heldReservationV1.operate` now goes through `createOperationGateV1` (`💾️storage/🚦️operation-gate`). An operation issued inside an admitted one (AsyncLocalStorage) runs under its parent's slot and never queues; a queued one says every minute who holds the slots, is cancelled by its signal and refuses after the queue deadline with `wait.operation-queue-stalled` (en/de, names holders and limit).
- Stage waits (`🏃️process/⏳️stage-wait`): progress every minute, finite deadline (6 h, queue 30 min, both in `🧬️schema/🔣️.json`), signal cancellation, typed en/de refusal naming the stage. Applied to: plan continuation ready (deadline armed once the build returned), component model publication drain and storage recheck, retained operation frame drain and verify, retained lifetime drain, compiler capacity scope child drain.
- Tests: `💾️storage/🧪️tests/🚦️operation-gate` (33 nested rechecks, stall, cancel) and `⏳️stage-wait/🧪️tests` with JSON cases and Python oracles, both pass. The legacy deadlock is modelled in the oracle, not exercised against the old code (the gate is new code). Not promoted; no repo run.

## Root cause (second recurrence, PID 94815): leaked plan continuation transaction

Evidence: the log shows `native-build plan continuation ready: finished after 3228 s`, then `retained operation frame drain: still waiting` growing without end, after the `1106 unit(s), 1 component(s) staged` summary.

Mechanism, from code reading in `component-pass/🟦️.ts` and `📥️inputs/🤲️continuations/🟦️.ts`:

- `planContinuations.start(own, execute)` runs `own` (the workspace-writer based cargo input owner) as a retained operation frame beneath the compiler workspace writer lifetime. The continuation inside it awaits `gate` after `ready` resolved, so that frame stays open until `planContinuations.close()` releases the gate.
- With `options.consume` set (the CAD acceptance consumes the staged component) the driver skips the early `close()` calls. The consumer thunk's `finally` closed only `inputContinuations`. `planContinuations.close()` was never called on that path, nor on the failure path.
- The frame of the plan owner therefore never settles, and the enclosing frame drain (`withCompilerWorkspaceBorrowV1` / writer lifetime) waits for it forever. It is a leaked gate rather than a strict cycle: nothing after the drain would ever have released it.

Fix: `retireInputOwnersV1(owners)` in the continuations module closes every transaction in order, always attempts all, and rethrows the first failure. The driver calls it with `[inputContinuations,planContinuations]` in the consumer thunk `finally`, in the early no-consume path, and in the failure `catch` before `disposeDriver`.

Tests: `📥️inputs/🤲️continuations/🧪️tests/🔚️retirement/` (JSON corpus, Python oracle, bun test; also an AST guard that the driver calls the helper in all three places). It failed before the helper existed (missing export) and passes now. The existing continuation test passes after relaxing its whitespace-sensitive AST comparison.
