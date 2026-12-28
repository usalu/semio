# Replica divergence read timeout audit (2026-12-28)

## Evidence

The three signed CAD runs `20261228T084351499Z-97104-2i8mgz`, `20261228T084351499Z-97103-rjprou`, and `20261228T084351499Z-97102-nkqo3q` all begin source-cut and candidate preparation within 0–4 seconds. Each reports no idle worker and waits in the scheduler queue; the last waiting lines are 103m50s, 112m44s, and 121m52s respectively. Each terminal fleet infrastructure error names the 7.5-second divergence-report deadline. The logs therefore locate the failed read at later revalidation, not at a two-hour initial read.

The exact reader in `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🩺️attest/🟦️.ts::fleetManifestDivergedOriginsV1` lists origins, reads each current attestation, and, when manifests or held drift could differ, also reads retirement records and published heads before producing a judgement. The reader does not consume a durable cached report. `fleetCheckoutReplicaV1` keeps the last successful divergence judgement only in that instance's memory: a 20-second refresh cadence and a 120-second maximum stale age. A timeout does not refresh the memo; a new observation after expiry must read current store evidence or fails closed. `listOriginsV1` has a five-second process-local cache; `readAttestationV1` reads live through the replace-safe retry. `readThroughReplacementV1` retries `ESTALE`/`EBADF`, not a slow NFS read.

## Bounded current probe

The same production `fleetManifestDivergedOriginsV1` was invoked read-only against `/Volumes/semio-store`, with a 12-second abort bound. It completed in 2,435 ms and returned `g1-m14` and `g1-server`. Separate read-only volume probes observed `statvfs` in 21 ms and a store-root listing in 640 ms. The store was therefore reachable and the exact report completed below its 7.5-second limit at probe time. These observations do not establish the mount's latency at the historical terminal attempts.

## Assessment

The code path is deliberately fail-closed and its cache rules do not permit an expired judgement to trust a worker. No deterministic source defect is established by these run logs. The common late timeout after a long queue wait, plus a successful exact report now, is more consistent with intermittent NFS/backend tail latency or concurrent refresh pressure than a permanently broken report reader. It is not possible to distinguish those causes from this error alone because the wrapper reports only the `divergence` source, not which filesystem subread was slow. Keep the 7.5-second deadline and 120-second stale cap unchanged; the useful next evidence would be per-phase/per-subread timings during an ordinary failed revalidation.

## Source evidence

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts`: `headDiverged`, local memo/TTL, and fail-closed timeout.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🩺️attest/🟦️.ts`: `fleetManifestDivergedOriginsV1`, `readAttestationV1`.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts`: origin listing cache and replacement retry.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts`, schema `🧭️replica/🧬️schema/🔣️.json`: 7,500 ms report deadline and 120,000 ms last-judgement staleness.
