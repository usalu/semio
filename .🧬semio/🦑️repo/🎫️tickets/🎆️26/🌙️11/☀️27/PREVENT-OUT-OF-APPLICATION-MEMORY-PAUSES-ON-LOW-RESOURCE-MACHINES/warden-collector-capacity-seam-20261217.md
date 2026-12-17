# Warden Collector Capacity Seam, 2026-12-17

No production change: the current reusable control does not expose a child-specific, affirmative admitted phase to the Warden. The 180-second outcome remains unresolved; no live processes were signalled or restarted and no build or test was run.

## Existing path

- `disk-watermark/🎛️controller/🟦️.ts` invokes `ports.run` inside `withDeadline(runMaximumMilliseconds, ...)`, records errors as failure unless its own controller was aborted, and releases the host lease in `finally`. Its request exposes `spawned` and human-readable `progress`, but no admission phase.
- `disk-watermark/🔌️real/🟦️.ts` uses raw `spawn` for the public dispatcher. `spawned` reports this launcher PID, before the launcher's own admission; stdout and stderr become progress. On child `error` it rejects, while `close` resolves. In particular, an abort-related error can arrive before `close`, so a new implementation must retain ownership until termination is confirmed, not assume a rejected promise means the process is gone.
- `🏗️build/📜️script.ts` enters `withBuildCapacityV1` in `door.capacity`; the admitted callback executes `door.admitted`. The child owns this boundary, not the Warden's `spawned` callback.
- `🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts` calls `beginAdmissionWaitV1` after writing the waiter and calls its returned end function in `finally`, before `holdHostGrantV1` or an alternate continuation. That end occurs on grant, cancellation, refusal and alternate continuation; inherited, handed-over and bypassed paths may invoke the body without this wait at all. Thus an `open`/`close` pair alone is not an affirmative grant event.
- `🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts` provides the schema-validated `admissionWaitEdgeOfLineV1`, `admissionWaitRelayEnvironmentV1` and `createAdmissionWaitRelayV1`. The relay feeds a **process-global** nested wait ledger; `admissionWaitedMillisecondsV1` credits the union of all waits in that process. The raw Warden spawn neither enables this relay nor feeds it. `🏃️process/🎛️owned-execution/🟦️.ts` demonstrates enabling and feeding the existing relay for managed children, but this global ledger is not a per-child phase or per-collector clock. `withDeadline` is a fixed wall-clock abort timer and does not consult the ledger.

## Recommended implementation boundary

Extend the existing owned-command/admission-control protocol with an explicit, schema-validated, invocation-correlated `queued`, `admitted` and terminal/refused lifecycle, and a per-child monotonic wait budget or clock. Emit admission only after the actual accepted or inherited grant is held; never infer it from a wait close, launcher spawn, locale-dependent progress, or status snapshots. Ensure nested waits and child exit are attributed to the correct invocation. Keep a separately bounded, cancellable queue wait and start or resume the collector execution budget only against that child's accepted execution; preserve the existing admission request, capacity policy, emergency escalation and failure backoff. On cancellation or deadline, keep the host-wide collector lease until confirmed child termination and do not start a replacement earlier. Publish distinct queue timeout, running timeout, refusal, nonzero exit and cancellation outcomes without treating a wait as successful collection.

Before shipping, add language-agnostic fixtures and independent-oracle tests for queued timeout, delayed admission and running timeout, inherited grants, refusal and cancellation, nested/unrelated waits, deadline-edge races, and delayed child close after abort. Assert no second collector starts before confirmed close and that hard-watermark escalation remains intact. These changes cross the existing command ownership/protocol boundary; they are outside a safe localized use of the current control.

## Source cut (SHA-256)

- `disk-watermark/🎛️controller/🟦️.ts`: `af3c61e85445c3720969dc7b6c3f78b8d7b6d555f1efd81b38db5a0d563c94fe`
- `disk-watermark/🔌️real/🟦️.ts`: `18b6557598a2e804b30c9fbad026c256c3a70f33cec1d350f30e509121782bf6`
- `🏗️build/📜️script.ts`: `e5c4b23c1d7b008f46f3bc6a59091caabf3373c2a7307261b0fd53d1d2af7083`
- `🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts`: `86427a9076b0931e28042451f1875fb26b267545150cdccd6d6ee2be084636e7`
- `🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts`: `7de115dcd131a20e2b1d2917466e2b14a28f20b1a8e6b161460d1e9b7adc2679`
- `🏃️process/🎛️owned-execution/🟦️.ts`: `20fe2310cdaf19e59e5ccfecab3bf6ffe16604ffa34629b0975ef4562ab8bb15`
