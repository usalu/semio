# Fleet worker readiness

Read-only individual `fleet why-not-ready --json` observations, 2026-12-27 around 14:44 UTC, at most three concurrent. All six responses had fresh observations and exit 1; none was ready for admission.

| Origin | Current readiness and reported blocker |
| --- | --- |
| g1-m10 | Degraded; native neutral-child failed with exit 124; last recorded cause reports stalled native build. Serves a previous implementation. |
| g1-m14 | Degraded; last native cause is failure compiling `semio-framework-repo-cache-custody`. Serves a previous implementation. |
| g1-m16 | Degraded; dependencies cache image requires 27,890 MiB with 19,040 MiB available. Serves a previous implementation. |
| g1-m17 | Degraded; last native failure reports seal promotion blocked by missing `🛤️lanes/🧩️records/🟦️.ts`. Serves a previous implementation. |
| g1-m18 | Not serving; promotion failed, with ENOENT reported under fleet-status. |
| g1-m22 | Sealed implementation serves, but launcher refuses `stage-held`. |

The observed readiness is fresh; recorded last causes may refer to older attempts and do not prove that the same file is missing in the current local tree. No heavy action or generic roster probe was started.

Further individual checks of g1-m03, g1-m07 and g1-m15 returned `store-unavailable` with no worker record; this is a status-store limitation and does not establish a worker-specific failure. The g1-server check returned `unknown-worker`. None yielded an admitted ready worker.
