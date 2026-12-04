ready to land: /Users/ueli/semio-wave-sp/1203/W1/stage

# W1 Why fleet Ready fell from 8/16 to 1/15 (12/03 14:30)

## Root cause
Workers do not hang in the workspace stage because a landed change broke it. They are there because the Ready refresh rule has a 24 h evidence limit, and the workspace stage cannot finish inside that window under the present churn.

- Refresh rule: `readyRefreshV1` (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts`) keeps a worker Ready while a stale stage re-verifies only if that stage was last verified within `refreshMaximumAgeMilliseconds` = 86,400,000 ms (schema `🧬️schema/🔣️.json`). Past that, the worker is plain not-ready and re-runs the stage cold.
- Evidence (`/Users/Shared/semio-store/v1/origins/<o>/ready-timings.json`, `ready.json`): last ok workspace run: g1-m01 23.2 h ago (still Ready, refreshing; drops in ~0.8 h), g1-m03 26.2 h, g1-m06 24.6 h, g1-m07 24.9 h, g1-m10 28.4 h, g1-m16 25.3 h (all `ready:false`, `readyMs` just over 24 h). The A30 Ready set (m01 m03 m06 m07 m10 m13 m14 m16, 12/02 22:17) had all been verified about 22-24 h before. They crossed the line one after another overnight and the fleet decayed to 1 Ready: a clock, not a regression.
- Why they cannot re-verify: the workspace stage is a graph slice read that needs 5-6.5 GB on 16 GB hosts and runs under host-capacity waits ("waiting for host capacity", "swap is crowded", queued 598 s), warden cancellations, and sidecar code restarts (`sidecar-code.json`: agent/graph/pool/spool roles go `current:false` within seconds of each landing and are restarted; the workspace read restarts "attempt 2"). One read takes 600-3900 s and is repeatedly invalidated (`1 of the 177038 files this command used changed on the live tree while it ran`).
- Not the cause: content store 507, L10 graph heap budget, H388f*: no worker log shows them. m05 (tools stage, 18 failed runs) and m09 (no record) and m14 (offline 5 h) are separate faults (see below).

## Fix (stage)
`refreshMaximumAgeMilliseconds` 86,400,000 -> 604,800,000 (7 days) in the ready schema, plus tests: the old-evidence test is renamed to the maximum age (still P-relative), and a new test shows a worker verified 6 days ago stays Ready and refreshing while the stage re-runs. The pure rule is already covered by the Python-oracle grid (maximum is per row).

Effect on landing: every worker with a persisted workspace verification younger than 7 days (m01, m03, m06, m07, m10, m16 and probably m13/m14/m15 per their local state) returns to Ready, refreshing, on the next supervisor turn; it keeps serving while its slice read completes in the background.

## Not fixed here
- g1-m02, g1-m04: no ok workspace run in their timings (m02 last workspace ok > 6 days): they must complete one cold run; N7/N5 (graph read) own that.
- g1-m05: tools stage 18 failed runs, "repository:command still running after 3966 s".
- g1-m09: never wrote a record. g1-m14: offline 5 h. g1-m11: beat 2.8 h stale.
- Coordinator child 41490 (`repo show projects`): not touched.
- Structural: the workspace stage re-run on each landing is the load driver; a later lane should make the ready probe read from the sealed slice of the previous generation.
