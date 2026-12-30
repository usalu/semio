# Process Observation Reconciliation

Server read failed or timed out: CalledProcessError

The runner failed at import before any test. The captured snapshot version is a strict additive extension of the observed local version but the fleet version must also be compared. Preserve both sides and rerun the process-credit tests.


At 20:43 a Bun script imported the hash-verified captured version without changing the live file. Four shared identity cases matched both that implementation and SQLite, four overlap cases matched expected totals and allocations, and four certificate checks passed. The first run failed due to a ticket-script variable shadowing `process`; it was corrected before the successful run. This does not validate all host-capacity behavior, prove snapshot freshness, or establish that the current fleet version matches. The test-runner and server-read paths remain blocked by the live missing export.


At 20:45 a guarded local restoration was refused because the observed source changed; the live file had concurrently become exactly the previously validated snapshot digest, so this agent did not overwrite it. The launcher recovered. The full process-credit suite then found two failures because the live sampling implementation lacks the per-process callback expected by the tests. A hash-verified `repo` lane snapshot contains that callback. Loading both captured modules in memory passed all 11 tests / 39 expectations including the independent SQLite oracle; both hooks were asserted. This is an unsealed live-tree run; the sampling candidate remains unapplied and must be reconciled with current fleet work.


At 20:49 the live sampling file also changed concurrently to the previously tested candidate SHA-256. A direct, unsealed run of the actual live process-credit suite passed 10 tests / 37 expectations, including its SQLite oracle. Neither live file was written by this agent. Drift and sealed verification are still separate questions.
