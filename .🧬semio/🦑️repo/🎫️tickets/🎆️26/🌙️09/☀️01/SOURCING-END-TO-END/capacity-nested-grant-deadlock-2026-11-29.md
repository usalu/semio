# Capacity deadlock of 2026-11-29 19:15: a grant that grows in place starved the queue

## Root cause

The machine-wide gate already resolves a hold-and-wait (`resolveHostHoldAndWaitV1`, `host-capacity/⛓️hold-and-wait`): when nothing is admitted and every running grant that is not lent waits for the growth of its own work for `wait.deadlockMilliseconds`, the youngest lowest-priority grant is preempted. A grant counted as "stalled" only when a waiter carried the label `unit-growth:<grant id>` (`hostGrowthOfV1`), the form used by compiler units that book memory beside the grant.

The graph plan (`graph-plan` grant, pid 50505, 4392 MB reserved, 3073 MB observed) grows differently. Its slice-pool worker is SIGSTOPped and `reservation.grow` (`growInPlace` in `🎫️gate`) calls `upgradeHostGrantV1`, which queues an upgrade waiter whose request id IS the id of the live grant (`upgrade: true`, label `graph-plan`). That waiter does not match `unit-growth:`, so:

- `growths` was empty, `stalled` empty, `roots.some(grant => !stalled.has(grant.id))` was true: verdict `none` for ever.
- The 5 other requests (3 to 7 GB) could not fit the ~500 MB spare, the plan held 3073 MB it could only return by finishing, and the plan could only finish after its growth was granted: a hold-and-wait the resolver was built for but could not see. The worker logged "held by the host, waiting for host capacity" for 2500+ s.

No second grant was requested by a child under a held grant in the strict sense (the nested path `reserveWithinParentGrantV1` already charges plans to the parent command grant and `hostAncestorDeadlockV1` already refuses a plan that can only wait for its ancestors); the stuck request was the grant's own in-place growth.

## Fix

`host-capacity/⛓️hold-and-wait/🟦️.ts`: new `hostStalledGrantV1(ledger, waiter)` answers the live, not lent grant a waiting request keeps from progressing: the grant of a `unit-growth:` label or the grant whose id the upgrade waiter carries (in-place growth). The resolver uses it for the growth set, the stalled set and the "does a waiter of a grant that stays fit" check (so the in-place waiter of a victim never counts as a reason to preempt). Event-driven: it runs inside the gate's existing evaluation under the ledger lock, no polling added; the preempt marker, grace and child termination are the existing path. No on-disk format, label or compat change; ordering of waiters (`hostGrowthOfV1`) is untouched.

## Files

- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/⛓️hold-and-wait/🟦️.ts` (fix)
- `…/🌡️host-capacity/🧪️tests/🪢️in-place-growth/🟦️.ts` (TS test), `🐍️.py` (independent Python oracle), `🧫️fixtures/🔣️.json` (language-agnostic scenarios: the incident, not waited long enough, lent grant, another progressing grant, in-place plus beside growth, nothing would ever fit)

## Verification

`repo capacity run --memory=1000 --cpu=1 -- bun test ./🧪️tests/🪢️in-place-growth/🟦️.ts ./🧪️tests/⛓️hold-and-wait/🟦️.ts` (from the host-capacity dir): 25 pass, 0 fail (new in-place-growth cases plus the existing hold-and-wait scenarios and oracle). Not run against the unfixed code: before the fix the stalled set is empty for an in-place waiter, so the resolver returns `none` by construction.

## Open items

- wasm needed: no (TypeScript host capacity only). The resident services and the `repo` daemon pick the code up on restart.
- A grant preempted this way ends its children after the preempt grace period; the graph service retries the plan like after any worker loss.
