# Layout Export Progress and Worker Lifecycle Proposal

## Findings

The active document browser actor does not use the React PluginRuntime driver. Store worker `actor-reservation/turn-effects` collects `spawn-job`, and `actor-reservation/poll-lanes` calls the shared `driveSpawnedJob` on its serialized `pollTail`. The latter reports only outer step index/status via `onStep`; `ui-patch-reconciliation` does not provide that callback. React's separate `PluginRuntime/handle-turn-drive` opens the module-local spawned-job ledger; it cannot observe this worker-owned route. The task owner observed zero Tasks rows while one PNG job advanced 579 useful receipts. This is runtime evidence of the missing inventory, not evidence that the job is stalled.

Layout already defines real semantic stages in `export/advance-commit-and-codec`: validate, plan, begin-encode, encode, base64 (or vector-projection), package-commit, complete; `paragraph-planning` and `frame-planning` set finer text-flow and frame-address stages. These are currently `StepContext.set_stage` diagnostic labels, not a declared progress publication. Export's checkpoint milestone tracks stage, raw and encoded bytes, and published chunks to determine committed work; these changing totals alone are not percentages. In base64, `base64_cursor` and a frozen output length can yield an exact phase-local byte count; projected-media projection has separate substages and must use its own known input length. Other stages should initially be indeterminate unless a frozen denominator is proved for that specific phase. No global percentage or fraction of stages should be fabricated.

`jobs.wit`'s `job-step-call` exposes retained spending and optional outcome, but no semantic observation. The shared `wireJobStep` drops running payloads. React's TaskManager can render determinate completed/total already, but sets spawned jobs to indeterminate. The WGPU renderer has its own job pump and ledger as well. A worker-only lifecycle message can make the active job visible, but cannot truthfully produce its semantic phase or a percentage. A progress change therefore crosses guest WIT, retained call/worker bridge, both renderers, and localized UI; no existing bounded typed guest-to-host semantic effect was found.

## Proposed Contract

Schema-first addition to `jobs.wit` (illustrative exact fields; retain the existing terminal outcome):

```wit
record job-progress-count { completed: u64, total: u64 }
record job-progress-observation {
  job: u64,
  operation: u64,
  generation: u64,
  phase: string,
  count: option<job-progress-count>,
}
// add to job-step-call:
progress: option<job-progress-observation>,
```

Constrain UTF-8 phase to 96 bytes and a declared localization key, validate `total > 0 && completed <= total`, and account its bounded copy in retained grants. No count means indeterminate. Counts are phase-local, monotone within the same phase and denominator, and may reset on phase change; do not compare across phases or report 100% as job terminal. The job, operation and generation are guest authority, not inferred from funding receipts. Record an explicit semantic observation at a committed guest work boundary; do not blindly export diagnostic `set_stage`, whose nested calls can override labels and whose lifecycle is not a public contract. Start with phase-only; add count only for provably stable denominators. Publish a phase transition promptly and coalesce the latest same-phase value at a bounded interval (250 ms), not one UI turn per work slice.

Merely adding a field to the outer step result is insufficient: the pending outer call encompasses many retained guest turns. The child driver must inspect each inner `job-step-call`, keep only the latest valid observation, and send an independent bounded worker notification while the outer promise remains pending. Forward through the store worker to ShellHost and into a shared job inventory keyed by scope, activation generation, actor/instance and job, with operation/generation checked once known. Apply the equivalent to shard client and WGPU/native host where applicable. Reject a stale generation, retired actor, invalid bounds, post-terminal event, and duplicate/out-of-order notification; terminal and cancellation clear pending coalesced updates. UI localizes phase identifiers in English and German and presents no default language.

## Lifecycle and Cancellation Prerequisite

Independently of semantic WIT, publish a bounded worker lifecycle inventory when the job is admitted and when it settles, and remove entries on reservation retirement. Route a per-job cancel request from the Tasks row back to the owning reservation using the same scope, activation generation, instance and job authority; validate all identities before touching the job. Cancellation is a distinct normal terminal path, must deliver the guest's owed completion, and must not retire the document owner or cancel sibling jobs. Admission, cancel-before-admission, terminal-before-cancel, duplicate cancel, and owner replacement need explicit state transitions and one terminal settlement.

A per-job AbortController alone is insufficient: `driveSpawnedJob` checks its signal before awaiting `stepJob`; while that call is pending, `cancelJob` is queued behind it on `pollTail`. User cancellation needs a cooperative interrupt visible at an inner retained-turn boundary to let the in-flight call return, then serialized guest cancellation and the owed completion; do not invoke the single-threaded guest concurrently or retire its owner. Current `driveSpawnedJobs` catches any failure, aborts siblings and rethrows, so user cancellation must not take that generic failure path. The exact inner interrupt mechanism requires design against the child transport and owner cancellation contract before implementation.

## Regression Plan

- A language-agnostic fixture exercises admission, correlated phase-only and determinate values, phase transitions, stale identity, invalid counts, cancellation and terminal ordering; run the same vectors through guest/host implementations and a third-party schema validator.
- A controlled retained child fixture holds one outer step pending through thousands of receipts while semantic observations advance; assert bounded latest-value notifications, no receipt-derived fraction, transition and terminal delivery, and no work amplification.
- Store-worker integration verifies a Tasks row before the outer step settles, per-job cancel during that pending step, guest completion exactly once, no owner retirement, unaffected siblings, and stale request rejection.
- Renderer tests cover both React and WGPU routes, indeterminate totals, localized accessibility text, coalescing, late notifications and cleanup. Browser regression verifies visible active Layout export and cancellation on the actual actor-reservation path. Compare real PNG/other export bytes with an independent decoder and preserve existing export correctness tests.

This is a source audit and design proposal. No progress implementation or heavy build/browser was run by this contributor.
