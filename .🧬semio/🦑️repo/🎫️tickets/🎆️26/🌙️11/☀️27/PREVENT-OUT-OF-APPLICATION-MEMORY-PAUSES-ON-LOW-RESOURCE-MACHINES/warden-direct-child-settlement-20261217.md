# Warden Direct Child Settlement, 2026-12-17

The currently checked source can release the host reclaim lease before the directly spawned collector's `close`: `runDiskWatermarkReclaimV1` rejects as soon as the child's `error` fires, and the controller releases the lease when `ports.run` settles. `spawn` receives the deadline signal, so an abort-related error can precede `close`. This is a source-level ordering possibility, not proof that a particular observed collector survived or that any descendant is owned.

`withDeadline` opens a timer that aborts its signal and then awaits the work; it neither races the work nor guarantees that the process exits. Warden `tick` remains asynchronous while the run is pending, but `stop()` without `detach` awaits the run. Code handover uses `stop({detach:true})`; the real lease record retains `childPid`, and a successor refuses it while the recorded owner or child PID is present. This does not identify a reparented descendant and it is not an immutable child start identity.

The existing `settleOwnedChildV1` in `🏃️process/🎛️owned-execution/🏁️settlement/🟦️.ts` normally resolves on `close`, but may instead resolve `force` after observed exit or `lost` after PID-liveness absence and grace; it waits indefinitely while the process remains live. Its grace and liveness intervals are 2000 and 250 ms. It is not a bounded, close-only settlement API, and a bare PID liveness observation is not a durable creation-time identity. `close` can itself wait for inherited streams after the direct process exits. The existing helper's `force` case establishes a direct exit event but not a close; `lost` establishes neither event.

A minimal local shape would retain the initial error and defer rejection until the same child emits `close`, keeping the existing lease and error outcome unchanged. An injected fake child could test error-before-close, successful close, spawn failure, cancellation, and a blocked second lease. However, that change makes normal `stop()` unbounded for a child that stays alive or loses `close`, and the existing helper does not meet the stricter close-only condition. Conversely, returning after a timer and releasing the lease creates the overlapping-child hazard. A bounded return with separate, durable lease custody until exact terminal confirmation is a broader ownership and handover change, and must account for owner death, lost events and PID reuse. No production change is made on this evidence. No signals, restarts or tests were performed.

## Source cut (SHA-256)

- `disk-watermark/🎛️controller/🟦️.ts`: `307c023420cd71cf89acd7e005891524a39a0b8b2d3336f5cfd19a91602a2a3c`
- `disk-watermark/🔌️real/🟦️.ts`: `18b6557598a2e804b30c9fbad026c256c3a70f33cec1d350f30e509121782bf6`
- `🏃️process/🎛️owned-execution/🏁️settlement/🟦️.ts`: `02ba9f84176e33cb11b737438849f45abd8b605ad86910323d1c491b9a9842b8`
- `⏳️async/🔔️event-wait/🟦️.ts`: `f301fdf12c450896831f393174008409f8035530bacf38a1f3ddedc4f55f32e2`
- `🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts`: `4b1fc4c4aa0b51648efa9c865d3a76d21538d20ca3d94f09b3eaa91522bfcd2b`
