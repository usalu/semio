# 🔬️ Profile 2026-12-13 (after reactor, tick-chain and TS host fixes)

Build: chain rebuilt 02:19 (component includes reactor fix 2/5 and tick fixes 3/4; support includes TS fixes 6/8/9). Probe `g3d-probe.ts "" 60` and `g3d-profile-1212.ts 60 10` against :6018.

## Timeline

| t | status (Column Height, Profile Radius, Side Count, Polygon, Vector, ExtrudeCurve, Preview) |
|---|---|
| 1.6 s | E E E Q C Q E |
| 13.1 s | E E E C E Q E |
| 16.1 s | E E E E E C E |
| 31.7 s | all Evaluated |

The journey budget is 4–6 s, so evaluation is still about 5× too slow.

## Findings

1. **The spin is gone.** There were 860 procedural turns in 60 s, against about 12k before. The worker goes idle at about t+50 s, so the tick chain now terminates, though about 20 s after the last node settles.
2. **Single turns are expensive.** The procedural shard worker is 94–99 % busy until t+45 s, almost all of it in wasm plus jco glue (`_lowerImportBackwardsCompat`, `AsyncTask`, `_withGlobalCurrentTaskMeta`).
   - Turns with no effects (`more-work`, `fx=''`): 646 turns, 9.0 s.
   - Turns with `send-message,send-message`: 36 turns, 11.6 s.
   - Single turns take 2–4.6 s of guest time, with 200–500 polls each; the worst is 4.6 s and 511 polls at t+40.
   - This matches "a tick at a changed revision still rebuilds the host" (`host_with_session` clones the snapshot) from `📓️tick-fix-1212.md`.
3. **The page still pumps.** Pings rise about 17k/s for the whole run, even at rest, and the page main thread is about 45 % busy.
   - The busy time is in the flow_core wasm `FlowProgramFeature::step`, `getDataViewMemory0` and `now`.
   - The pump backoff from the TS host fix is not effective in the served bundle, or a different pump runs.
4. **Two page errors appear after settle.**
   - `undeclared refusal interactive-job.worker-continuation: InvariantViolated: original page allocation attempt is occupied`
   - `… WorkLimit: original geometry membership must finish before another baseline capture`

## Next

- Make a tick at a changed revision cheap: a warm host, no snapshot clone, no full re-serialization. Measure each turn's cost natively.
- Stop the page pump at rest.
- Fix the two worker-continuation refusals.
