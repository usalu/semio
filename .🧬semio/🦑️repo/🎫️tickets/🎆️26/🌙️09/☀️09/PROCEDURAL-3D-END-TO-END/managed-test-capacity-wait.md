# Managed Test Capacity Wait

The streaming test's current retained request asks for 768 MB with a 512 MB minimum. Its host evaluation was admissible, but the general lane had no room. At the sampled ledger, two build holds of 3584 and 5632 MB and two live idle cargo-growth holds of 3072 and 1546 MB totalled 13834 MB. The lane budget was 14336 MB less the 1536 MB interactive reserve, or 12800 MB. The idle growth holds were charged zero by host idle accounting but remained gross reservations in the lane calculation. No priority order change alone releases those genuine holds.

The other capacity waiter was the live disk-watermark GC command, behind the test. The separate scheduler run-many waiter was not the general-lane blocker. No process or capacity state was modified.

The official `SEMIO_HOST_CAPACITY_PRIORITY=interactive` environment is consumed when `test-file` sizes a new request. An interactive request uses the reserved lane, subject to all host capacity checks. At the sample, its 1536 MB reserve had a 215 MB interactive hold, leaving 1321 MB before future changes. A new invocation could use:

```sh
SEMIO_LANGUAGE=en SEMIO_HOST_CAPACITY_PRIORITY=interactive repo test-file --json '🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧪️tests/🌊️streaming/🟦️.ts'
```

This cannot change an already-running process. The host status displayed the existing waiter as `top`, but the lane receives the immutable original request priority, whereas status can show promoted top marks. The scheduler priority reset removes a mark; it does not rewrite a live request's original class. The proposed new request is not guaranteed admission under a later sample, and no new test was launched during this review.
