# Detached graph publication custody

The current graph inventory calls publishAfterReadV1 without awaiting it. publishSealedPlanV1 awaits fleetFetchSettleV1 before listHalvesV1 reads local persisted halves. The captured invocation signal and caller custody can therefore retire while publication is suspended; the detached continuation must not use that expired authority.

Moving listHalvesV1 before the await is not a short bounded capture: it synchronously enumerates every matching half and decodes each record, and the number of records is unbounded. The builder election also invokes a synchronous fleet status subprocess with a 30 second timeout. The existing background collector starts a fresh top-level repo command with a sanitized environment, but no equivalent registered fleet-plan publisher and its independently issued Original were found.

A safe fix needs an independently admitted background publication operation with its own Original, exact image read custody and a bounded cancellable/yielding capture of the required verified halves, followed by custody release before network publication. It must preserve seal hash checks and only publish after all named blobs are durable. No code change was made because reordering the current unbounded synchronous listing would violate the short-custody requirement, and inventing background authority is unsafe.
