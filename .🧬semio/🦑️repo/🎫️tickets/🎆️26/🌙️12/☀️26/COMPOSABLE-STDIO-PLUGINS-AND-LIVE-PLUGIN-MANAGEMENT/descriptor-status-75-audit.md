# Descriptor status 75 retry

The active log reports a verified graph plan followed by execution exit 75 and `Restarting with the current implementation (1 of 6)`. The preceding visible lines identify no specific cause for that status; the earlier authorizer source-change message belongs to a prior retry and should not be assumed to explain this one. `🦑️repo/📓️build-guide.md:93` defines 75 as a declared restart for several implementation, format, graph or source-churn conditions, automatically retried up to six times. One occurrence is not evidence of a repeatable defect.

The retry reports retaining the 2456 MiB grant, then says takeover was denied because the offered process differed, and subsequently says the nested run uses 640 MiB of that grant without charging the machine again. These lines do not alone prove a deadlock or duplicate charge. Continue observing the existing owner and its final receipt; no process or resource was changed.

At 03:14 UTC the live retry resumed on a reduced 1,664 MB graph slice. At 03:15 UTC it had checked ten source observations and was seeding owner facts from its inventory memo. This was the same active publisher. The Rust test was also confirmed alive during the same poll. There was no new release receipt.

At 03:19 UTC both exact runs were live. The publisher had moved from memory admission to the graph service's single-worker pool, where an active worker occupied the only slot. The host reported no idle grants or deadlock. The largest set of background MCP grants belonged to a live anchored repo session, so no reclaimable orphan was established. The local fleet replica cut was over eight minutes old at 03:17 UTC. No duplicate or destructive recovery was started.
