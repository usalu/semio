# Graph Follow Stall

## Symptom
`repo run @semio-tech/semio-tech-play:build --source=live` printed one follow (line 1699 of `play-build-2.txt`, "follow 1 of 64") and afterwards only "the slice worker has reported nothing for N s (held by the host, ...)" for 3700 s. The log shows two long quiet stretches: about 3150 s before the follow (old service, pinned implementation `cab9a5ce5d93`) and about 3740 s after a worker restart ("used 2877 MB against its 2264 MB reservation ...", log line 2176).

## Root cause
1. The client's silence detection (`exchange` in `resident/client/plan`) treated every frame as life: `heard()` ran for any `progress` frame. The service sends a `slice` progress frame every 2 s for a quiet worker (typed notice `worker-quiet`, `observed` absent) and `alive` keepalives. So `planSilenceMilliseconds` (120 s) and the probe path never fired, and the client could not tell "service keeps the plan" from "worker does original work".
2. The only service-side exit for a replaced (superseded or reload) service is the drain stall: `drainStallMilliseconds` = 30 min without an observed work frame, plus the 60 s grace and the time before the replacement. A worker held without any observation is therefore kept for about an hour in the worst case. The client has nothing of its own that ends the wait earlier, and when the stopping service never closes the connection no `lost`/`handover` ever reaches it, so the follow logic (which needs an end signal) is never entered.
3. Nothing bounded a quiet plan on a service that is not replaced either; that case still waits (a successor would only join the same job), which is by design and not changed.

## Fix
- `resident/client/plan/🟨️.mjs`: `exchange` now separates original work (`originalWorkV1`: any load/plan phase, a slice frame with `observed: true`, an acceptance, a slice report) from keepalive (`alive`, `queued`, unobserved slice frames). When the plan has seen no original work for `replacedQuietMilliseconds` and the settled implementation (`settled ?? identify`) differs from the connected one, the exchange ends as `silent` with branch `replaced-quiet`. `requestPlanV1` then derives cause `replaced` through `serviceEndCauseV1` and follows the successor with the existing follow budget; closing the old connection also abandons the stuck job on the stopping service.
- Policy `replacedQuietMilliseconds` = 600000 in `resident/schema/🔣️.json` (below the 30 min drain stall), texts `host-silent-branch-replaced-quiet` in en and de.
- A service that is not replaced is untouched.

## Tests
`resident/tests/quiet-service/🟦️.ts`: a replaced service with keepalive-only slice progress is followed (2 plans, "follow 1 of"), the same keepalive without replacement is not asked again, and the policy list contains the new bound.
