# Graph successor follow: join instead of refuse

## Symptom
A waiting `repo run` client followed a replaced generation ("follow 1 of 64") and then failed with `Verified successor is unavailable; refusing to start it with the original implementation`, while another client was already waiting on the new generation. The follow text also read "...implementation the successo;".

## Root cause
1. `requestInvocationPlanInnerV1` (`build/🧭️invocation/🛰️plan/🟦️.ts`) gave the plan client a `spawnService` that threw for every implementation other than the one the client started with. After a follow the client asks for the successor; when no service answers yet (the other client's start has no pid row, e.g. launchd, or is not up yet) `connectHostV1` calls `spawnService` for the successor and hit the throw. Joining the successor another client starts was impossible: a race ended the read.
2. `serviceEndMessageV1` sliced the fallback "the successor" to 12 chars ("the successo") and put it in the "settled implementation {next}" text; hand-over causes carry no `next`.

## Fix
- `successorSpawnV1` (same file): original implementation or live tree -> start as asked (the command runs the current files); sealed successor -> return a joining handle: alive for the start-timeout grace or while a start row of the successor names a living process, so the connect loop waits for the new-seal client's service; afterwards "lost" lets the bounded lost-start retry try again. No refusal.
- `startingServiceV1` exported from the resident module (`🟨️.mjs`, `🟨️.d.mts`).
- `serviceEndMessageV1`: no fake `next`; a cause without a known successor uses `host-service-handover-follow` (whole sentence in both languages).

## Tests
Language-agnostic cases `build/🏡️resident/🧪️tests/🤝️handover/📡️follow.json` (+ `📡️follow-schema.json`, validated with ajv; alive oracle in SQLite) exercised in `🤝️handover/🟦️.ts`. Bun results: handover 8 pass, quiet-service 12 pass, supersession-drain 7 pass, service-end 2 pass.
