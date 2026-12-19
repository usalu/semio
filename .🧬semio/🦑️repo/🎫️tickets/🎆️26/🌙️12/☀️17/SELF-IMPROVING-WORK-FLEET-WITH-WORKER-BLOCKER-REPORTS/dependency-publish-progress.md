# Dependency store: publish progress, lock bound, lease reclaim, ownership index

Blockers: g1-m18-85 (pack publish without heartbeat), g1-server-229 (`dependencies lock` spun 5 h),
g1-server-815 (`dependencies ensure` re-walks ~1.2M ownership entries exclusively).

## Root causes

1. **g1-m18-85.** `fleetInstallPublishV1` packed a 547 MB generation (gzip tar per unit) and published
   `stage: "publish"` only after the whole pack; no `control.publish` happened while bytes streamed, so the
   no-progress watchdog saw 18 silent minutes and killed the readiness run.
2. **g1-server-229.** `runJavascriptDependencyStoreLockV1` walked the whole workspace ownership cold: unlike the
   sync producer it never seeded the persisted ownership listing index and never wrote it, so every `lock` (three
   concurrent ones) re-walked 1M+ steps at about 400 per second while publishing the walk as `exclusive`. Nothing
   bounded the command: its counter kept moving slowly, so the 10 minute stuck rule never fired, and the polite
   waiters (`acquireConcurrentLeaseV1`, `retryWhileDependencyStoreBusyV1`) judged the holder by pid and registry
   renewal only, with zero-timeout acquisition, so the existing yield/reclaim machinery (which lives in the queued
   acquisition) never ran for them.
3. **g1-server-815.** The same cold walk in `ensure`: the index (`encodeOwnershipIndexV1`) threw
   `Ownership index capacity exceeded` past 1,048,576 rows or 64 MiB, and the producer swallows that error, so a
   large workspace never persisted any index and every ensure walked everything again, publishing every step
   `exclusive`.

## Changes (schema first)

- `fleet-fetch/schema`: `installProgressBytes` (4 MiB). `fleet-fetch/install`: `FleetInstallProgressV1`, request
  `progress` step (awaited, so cancellation stops the publish), `pack` events every `installProgressBytes`,
  `packFleetUnitV1(..., advance)` streams every gzip chunk. Producer wires it to
  `control.publish("dependencies:fleet-pack:<bytes>:<units>/<total>")` (counter-watched, moves with every chunk).
- `concurrent/schema`: `lock` bound (30 min wall time, 10 min without a moved progress line, 5 s poll, 15 s abort
  grace), bilingual texts `lockWallTime`/`lockNoProgress`, holder `progressSilentMs`.
  `concurrentLockBreachV1` (pure) and `boundConcurrentLockV1` (abort through the store frame `stop`, grace for the
  run to unwind so its leases are released by their owners, then the bilingual refusal and a
  `[DATA] Store dependency lock bound` line). The progress clock is `tapLeaseProgressV1`: moved counters only,
  never CPU time.
- `leases/standing`: `tapLeaseProgressV1`; stuck bounds (10 min) for the bindings and generation-writer leases.
- Waiters reclaim by progress, not pid: holder rows carry `progressSilentMs` from the registry standing;
  `acquireConcurrentLeaseV1` and `retryWhileDependencyStoreBusyV1` call the existing
  `observeLeaseHolderV1` (request or terminate per `SEMIO_LEASE_RECLAIM`, identity-verified, grace) on every
  progress round for an exclusive non-ancestor holder.
- Ownership: the lock now seeds and persists the index like the sync producer; the walk of both is published
  `shared` (read-only; the index write is content addressed and atomic); `encodeOwnershipIndexV1` keeps the first
  rows in byte order past the row/byte bound instead of refusing (each row is trusted only under its live stamp, so
  a partial index is as sound as a full one).

## Tests

- `concurrent/tests/lock-bound.test.ts` (+ `lock-bound.json`): breach rule equals a Python model; abort, bilingual
  message, grace and clean-up on fake ports.
- `fleet-fetch/install/tests/📶️pack-progress`: gzip bytes stream through the step, sum equals the blob size; a
  throwing step ends the pack.
- `incremental/tests/🗂️ownership-capacity`: truncation by rows and by bytes round-trips.

## Open points

- Encoding/decoding the index costs about 28 us and 50 us per row; a million-row index costs about 80 s once
  versus ~50 min per walk. A packed/binary row format is a follow-up.
- The test machine ran at load average ~180 during verification; several publish tests of
  `fleet-fetch/install` exceed their default 5 s timeout under that load.
