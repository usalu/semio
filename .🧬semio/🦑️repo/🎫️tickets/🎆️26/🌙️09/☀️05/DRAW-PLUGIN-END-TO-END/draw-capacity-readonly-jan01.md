# Draw native admission, read-only check

The local capacity snapshot showed 10 running grants, 13 waiting requests and no idle grants. PID 15480 remained queued for 512 MB; one sample reported a 927 MB shortfall after governed charges. All ten listed grant PIDs and the native runner and replica PIDs existed at the process-existence probe (20270101T124241872Z-83684-khwjwu). Existence alone does not establish useful work or exclude a zombie, but the capacity report identified no idle grant, no deadlock and no proven orphan. The lease status reported one progressing graph-service holder and no cycle.

The documented capacity command automatically reclaims grants of dead processes. Fleet collection's leaked-processes class is limited to repository work whose owner is gone, uncovered by a live grant, old enough and large enough; no sampled holder was shown to meet those conditions. No process, grant, service or floor was changed.

Fleet readiness remained mixed: the local worker was degraded; other workers had stale records, holds, disk or memory problems, or degraded readiness. The supported fleet operation route does not establish an equivalent official browser-describe run record for the existing release chain. No immediate safe actionable admission route was demonstrated. The current waiting request should remain in the governed queue.
