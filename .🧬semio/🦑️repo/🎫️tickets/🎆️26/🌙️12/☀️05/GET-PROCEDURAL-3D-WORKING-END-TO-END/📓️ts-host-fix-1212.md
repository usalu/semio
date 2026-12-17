# TS host fixes 6, 8, 9 (profile-1212)

## Fix 8: page-side flow host pump spin
Cause of the spin: `createFlowHost` `pump` re-scheduled `step` for as long as `state.pending.size > 0` with no regard to whether a poll yielded anything. Wasm is passive (it only advances inside `flow_bridge_poll`), so a request that never gets a reply made every round an empty poll, rescheduled on a MessageChannel/`setTimeout(0)` alternation: 17k rounds/s.

Which request is held: NOT established from source or from the real wasm. Probe `ts-host-fix-pending-probe.mjs` (node, real `flow_core_bg.wasm` from the served package, no browser) opens a session, runs catalogueJson/snapshotJson/attachSurface (no GPU)/renderFrame, then idles: `state.pending` is empty and 0 rounds run. So the held request is created only by the live app path (GPU attach/surface status or a task whose reply the guest withholds). The session `open` request is not it (its reply is consumed by `createFlowFeatures` before the lifetime is registered). To name it in the browser, call `host.heldRequests()` (new; `[{requestId, operation, cancelRequested}]`) once from the console/probe.

Fix (independent of which request it is): the pump now backs off by evidence.
- A round is idle when it delivered no message, nothing is blocked, and it cost under 2 ms.
- First 8 idle rounds poll back to back; then the delay doubles 1, 2, 4, ... up to 32 ms (`flowPumpIdleDelay`, `FLOW_PUMP_IDLE_FREE_ROUNDS`, `FLOW_PUMP_IDLE_MAXIMUM_DELAY_MS`). A poll that does real guest work (2 ms or more) or delivers anything resets the counter, so a slow guest turn is not throttled.
- Event-driven wake: `start`, `cancel`, `close` and `sessionLifetime.close` call `pump()`, which now wakes a backed-off pump at once (ticketed reschedule, stale timers ignored).
- `schedule(step, delayMs)`: the default scheduler uses `setTimeout` for delays, MessageChannel/timer alternation for 0.
Expected: 17k rounds/s becomes about 30 rounds/s at rest (32 ms ceiling), request-to-poll latency unchanged on activity.

## Fix 9: extension invokes of one turn concurrent
`dispatchInvokeExtensionEffect` wrapped invoke plus completion in `serializePerActor(requesterActorKey, ...)`, so the second invoke of a turn waited for the first's whole kernel run. Now `invokeCapturedExtensionEffect` (assert active, invoke, fault mapping) runs concurrently and only `deliverCapturedExtensionOutcome` (`completion.complete`) is serialized per requester. Correlation is by `req` carried in the captured completion, so ordering of answers follows completion order per actor; each answer is delivered exactly once. `runInvokeExtensionEffect` is unchanged in behaviour. `beginCancellableExtensionRequest` already keyed a set per actor, so concurrent in-flight requests cancel together.
The old test "cancels queued evaluation after replacement" encoded queued invoke; updated to "queued delivery": invoke now runs at once, delivery after replacement is refused (`complete`/`publish` not called).

## Fix 6: worker drive loop
Message handler (`turn` drive): `await driveYield()` ran before every poll (one MessageChannel macrotask per guest poll, up to 512 per crossing) and `operationClockUs()` (wasi shim `now`, two BigInts) ran every iteration. Now the drive yields only when `performance.now() - sliceStartedMs >= SHARD_TURN_DRIVE_YIELD_SLICE_MS` (2 ms, contract constant, helper `shardDriveYieldDue`); the guest-clock deadline check runs only at those slice boundaries (fuel check stays per poll as a plain property read); input and closed checks run at every loop top and after each yield. Host messages are delivered within 2 ms plus one poll. The pinned law `monotonicClock.now() / 1000n` in the bootstrap is untouched.

## Tests
- `flow wasm tests/host` (`🌊️flow/🕸️wasm/🧪️tests/🖥️host/🟨️.js`): idle delay law, ceiling, held request does not spin (under 100 rounds in 400 ms with a MockFlowBridge hold), a new request wakes a backed-off pump (under 20 ms), cancel drains.
- `extension-invocation` (`📺️renderer/🧑‍🎨engine/🧪️tests/🪝️extension-invocation/🟦️.ts`): new concurrency test (both invokes entered before either answer, both delivered), replacement test updated. One pre-existing unrelated failure there: "preserves a typed extension fault" gets an extra `retainedProgress` field on the decoded fault (comes from concurrent fault-pack edits, not from this change).
- `shard-worker drive-yield-slice` (`🔌️plugin/🌐️browser-bundle/🏗️materialization/🧪️tests/⏱️drive-yield-slice/🟦️.ts`): predicate law, 1000 cheap polls yield once per slice, handler has exactly one guarded `driveYield`.

Probe kept: `ts-host-fix-pending-probe.mjs` (node, args: package dir, host module path).
