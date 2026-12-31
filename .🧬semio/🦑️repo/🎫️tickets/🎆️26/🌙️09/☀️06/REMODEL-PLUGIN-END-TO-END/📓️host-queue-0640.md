# Host queue observation

At approximately 06:40 UTC, capacity request `IszTVAtb6_QqLrV4Hooqfg` requested 2,850 MB for PID 98381. Its process ancestry identified a Nest browser-site invocation, so it belonged to peer work. The observed Remodel browser-site request was `drGewmOW62MfXQ6lnQC_xQ` (PID 95587, 768 MB); the lock refresh was `d69ccd24f97fe367376df606a01d1783` (PID 91451, 512 MB). These are transient queue observations, not current-state claims.

A recent 256 MB tooling grant was recorded as backfilled behind three requests. The capacity gate permits bounded backfill only when it fits alongside the head request's needs, preserving memory and pressure protections. Observed spare memory alone does not establish that another request can be admitted.

The supported targeted interface is `repo scheduler prioritize <request-id> --priority=top`. The host-capacity status owner matches an exact request ID, session, or label in `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts`. A top mark changes scheduling order and can delay peer requests; it does not preempt running grants or remove memory, swap, or floor checks. Re-read capacity status before targeting a current request. No priority, process, or capacity changes were made.
