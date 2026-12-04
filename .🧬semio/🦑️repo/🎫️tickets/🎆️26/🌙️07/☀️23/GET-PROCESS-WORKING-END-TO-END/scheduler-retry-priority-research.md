# Scheduler Retry Priority Research

A compatible, ownership-safe automatic restoration for already-running old scheduler clients cannot be established from the available checkpoint. No scheduler code was changed.

## Evidence

- `scheduler/🟦️.ts` folds a lost queued ticket through `settle` and `finish` when it is the last live ticket. `finish` removes the job and stores only job ID, key, exit, time, ticket IDs, estimate class and optional cancellation information. The operator top flag, original ticket agent, workspace, verified process identity, and full request are gone.
- `scheduler/💾️store/🟦️.ts` checkpoints state and truncates the journal after `compactEveryEvents` (512). An older process can fold the loss and compact before an updated observer sees the events, making the discarded ownership and priority evidence unavailable.
- `scheduler/🎟️ticket/🟦️.ts` old clients resubmit with `request.id~N` after a finished cancelled or runner-lost result, up to three times. Their old submission code emits a `submitted` event without a priority event. Their reducer does not infer a top mark. A reducer-only inference in updated clients therefore disagrees with old readers and can be removed by an old checkpoint.
- The checkpointed job omits original estimate fields, so even before loss it does not prove full request equality. Matching key and retry suffix alone is insufficient to distinguish a verified owned self-retry from an unrelated request or foreign watcher.

## Safe direction

A coordinated protocol rollout can persist the full original request and verified owner identity, retain a bounded queued-loss lineage with explicit top status, and emit the existing `prioritized` event only after validating the exact self-retry and consuming that lineage. Explicit cancellation, attached watchers, changed identities and expired lineage must not qualify. However, a rollout must first ensure all writers preserve the necessary evidence and emit the event; it cannot retroactively reconstruct missing evidence in old checkpoints. The required mixed-version behavior needs an explicit compatibility or coordination decision before implementation.
