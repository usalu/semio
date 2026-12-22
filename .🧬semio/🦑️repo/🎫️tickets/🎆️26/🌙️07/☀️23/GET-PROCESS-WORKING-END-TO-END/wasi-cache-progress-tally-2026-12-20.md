# WASI reuse progress tally

For attempt `0f64159f27b2f691edec1a5cf75576c6206ec1bba514b7fdf1dc9d1f9990d1b9`, the exact attempt-scoped `m/u/x/g.jsonl` and `m/u/y/lookups*.jsonl` records at the observation contained 204 misses, 204 publications, two local hits and no fleet hits. Miss lookup records carried no remote key. The run log `process-playground-live-retry-2223.log` instead displayed 84 local and 226 fleet reused at 1.6 minutes, then 86 local and 226 fleet after two further local hits.

All rows currently in the shared `g.jsonl` total exactly 86 `hit` and 226 `remote-hit` events; all 226 remote hits are from earlier attempts and only two of the local hits belong to this attempt. `createUnitReuseTallyV1` in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧮️phase-ledger/🟦️.ts:152–168` tails a shared lane, filters by event kind but not attempt, and restarts at offset zero if the file shrinks without clearing counts. The matching historical totals support replay after shrink/rotation or otherwise inclusion of shared-log rows; the precise file transition was not observed directly. This is progress accounting evidence, not evidence that the remote-off child fetched 226 Fleet units.

For release matrix diagnostics, use attempt-scoped lookup/event identities rather than the lane-wide live reuse summary. No runtime, environment, service, or build was modified.
