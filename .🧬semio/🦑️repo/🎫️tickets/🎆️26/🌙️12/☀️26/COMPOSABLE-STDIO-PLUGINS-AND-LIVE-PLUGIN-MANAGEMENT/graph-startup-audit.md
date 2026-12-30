# Graph startup audit

The observed graph-plan waiter (PID 442) requested 6010 MB while host admission headroom was -2127 MB. The lease snapshot reported no deadlock cycles. These are point-in-time values, not a diagnosis of the earlier 30-minute wait. Use repo leases status --json --all, repo capacity status --json, and repo scheduler status --json to observe current waiters, grants, queue reasons, and progress. Cancel only the requesting operation through its owning task if needed; allow admission to recover as capacity becomes available.

source.served sealed:<digest> is emitted by sealed source execution after its implementation pointer is selected; it is not itself a graph progress counter. Source: 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📥️execution/🟦️.ts.

repo fleet run graph --on=any runs under fleet admission and the remote-operation contract adopts the worker’s sealed graph generation by manifest digest on the requester. See remote-operation/⌨️command/🟦️.ts and its policy tests. This alone does not establish that a graph reader already in progress switches to the newly adopted generation; do not assume that it does. Adoption itself has capacity and foreground-work checks.

## Owner discovery follow-up

The later sample showed PID 8073 as a captured slice-worker and child 15546 as a captured walk-farm-child, both using CPU. The reported workspace owner remains in scoped discovery. The counters for completed owners and checkpoint writes advance after an owner question returns, so a flat count does not establish a deadlock or identify the inner step. The parent records activeOwner.operation only for discovery invoked locally; the farm path does not pass that callback. The underlying owner phases include declaration, catalog-targets, command-sources, native-closure, normalization, native-preparation, source-inputs and source-closure. A precise active subphase was unavailable in the flat wrapper transcript. No specific defect was established. See graph/📥️load/🟦️.ts:207–240, 364–402 and graph/📥️inference/🔎️owner-discovery/🟨️.mjs:426–513.
