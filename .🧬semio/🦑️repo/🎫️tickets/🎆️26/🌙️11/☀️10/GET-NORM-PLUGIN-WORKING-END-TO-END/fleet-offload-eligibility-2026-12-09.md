# Fleet Offload Eligibility

Worker readiness (`ready`, workspace 5/5) is distinct from scheduler placement. A candidate must be another origin with matching platform, toolchain and action, an available non-draining worker slot and waiter, sufficient physical headroom for the predicted peak, acceptable pressure and no applicable refusal cooldown. A partially timed-out worker summary cannot prove availability.

The scheduler-facing read-only interface is `fleetIdleSlotsV1(environment, { peakMegabytes })` in `🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🚦️admission/🟦️.ts`. It makes the repo-signed GET `/v1/fleet/idle?origin=<own>&peak=<MiB>`, uses the scheduler's live placement accounting, and enqueues no action. The return is the number of eligible action slots, zero if the answered query has none, or null if offload is disabled, no scheduler is published or it did not answer. This is momentary, not a reservation. The scheduler has a separate link-aware query for expensive linked finals. No public CLI wrapper for the exact probe was identified in this source survey; `repo fleet status --section=workers` is useful context but does not replace it. The API handles signing internally and callers should not print credentials.

No fleet action or compute job was launched for this review.

The local scheduler probe returned zero eligible slots at 2,611 MiB and 4,096 MiB at 22:30 CET. A second 2,611 MiB probe at 22:43 CET also returned zero. The signed cut continued through native execution.
