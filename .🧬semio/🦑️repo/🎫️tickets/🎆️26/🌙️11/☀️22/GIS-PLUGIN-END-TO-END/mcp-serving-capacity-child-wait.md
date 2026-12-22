# MCP serving reservation while independently admitted work waits

The serving owner `serving.ts` serializes transitions for the original service reservation. Its `begin` increments activity before admission and rebuilds a reduced grant; the returned end decrements it. `idle` calls `serve` only if no activity remains and a warm or live server exists. It exposes no scoped suspension of accepted activity. The issued invocation service port exposes only `serve` and `rebuild`.

The gateway wraps complete model and preparation operations in `active`, including prerequisite work, the local promise queue, the host exclusive-key queue and the build. The playground child clears the parent grant and receives independent admission. The observed separate wait and parent reservation follow these interfaces.

No existing API safely parks the waiting activity. Raw service-port calls bypass the active count and serialized reduced/rebuild state, potentially allowing another operation to run or parent continuation to resume unbooked. Cold-unready service cannot demote. `runPlaygroundStageV1` awaits `runOwnedCommand`, which performs asynchronous parent-side routing, spawn, progress callbacks, output forwarding and cleanup; an outer promise wrapper would also run that work after reduction. Its `onSpawn` is synchronous and is not a paired pre-continuation async handoff.

A safe change needs an owned, per-activity suspension handshake with overlapping-activity accounting, serialized rebooking before all parent continuation, cancellation and close drainage, plus a real child or exclusive admission handoff that keeps parent progress, output and cleanup within funded custody. The present boundary cannot supply that guarantee; no production change or process intervention was made.
