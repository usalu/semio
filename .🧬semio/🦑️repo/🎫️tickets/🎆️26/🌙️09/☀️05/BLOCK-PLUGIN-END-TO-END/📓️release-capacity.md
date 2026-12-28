# Block release capacity

The native Block and Puzzle release processes remain live and queued. At 07:12 UTC the scheduler reported minus 676 MB headroom after reservations and 1,087 MB reachable after managed work had ended. Older Cargo requests still held their authored minimums and were reported as waiting for queue order. During later polls the Block request alternated between queue order and genuine memory shortfall.

The Rust admission gate previously kept its unreachable time inside the waiting process. The shared queue evaluator reads that time from the ledger to determine when an unreachable request should yield. Native admission now publishes and clears that clock on the exact owned arrival while holding the existing writer lock. The original process, request ID, and arrival remain the same. A stale writer cannot update the replacement row. A queue-order decision is counted toward the clock only when the least usable reservation also exceeds the current reachable capacity. The memory floor, ordinary wait policy, and growth request handling are unchanged.

The independent five-step reachability oracle passed under `20261228T071813302Z-55883-oys85h`. The current TypeScript scheduler and its independent Python unreachable-head suite both passed under `20261228T071906404Z-58273-cdu51v`. The Rust syntax and diff checks passed under `20261228T071813306Z-55881-kz3bus` and `20261228T071813303Z-55882-hh1bul`. The native gate test includes atomic publication, recovery, stale-writer refusal, and retirement of the exact latest row. That test still needs the native runner.

Fleet status is reachable again. Block 3D Cargo checking could not find an eligible worker with 3,072 MB headroom. The lower-budget fleet test for the native gate entered the scheduler under `20261228T071920626Z-58961-r1z7ym` and remains live. The patch has not been installed in the already-running local scheduler. The browser release remains the previously verified Pages receipt.

### 08:40 UTC repository gate recheck

The Block release descriptor and both Puzzle browser builds are still in live capacity queues. The local governor reports insufficient spare memory and an older request. The only worker reported free in the fleet host view, g1-m12, has no current setup readiness record. Its readiness recorder was 8,744 minutes old despite a recent machine heartbeat. No remote test was resubmitted to that worker.

The local repository seal also reports an incomplete Flow receipt provider. The live caller `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🎯️flow-task/🟦️.ts` imports `withSnapshotFlowReceiptV1`, which is absent from the source grant module’s exports. The blocker report endpoint returned a corrupt event log error for g1-server staged append size. The observed paths and command receipts are `20261228T084017186Z-88129-nsqcwx` and `20261228T084031305Z-88760-0oukuq`.

### Release queue refresh on December 28

The previous Block descriptor and both Puzzle browser handles disappeared. The process table showed no matching workers and the managed Vite cache still contained only the previous Block artifact. The Block descriptor was restarted first as handle `76414`, using source snapshots and the managed local release path. Its first capacity sample reported 332 MB spare against 768 MB required. The native Block3D retained archive round trip remains live behind its ZIP prerequisite.

At 09:23 UTC the Block descriptor handle `76414` was still alive and awaiting the initial 768 MB grant. The direct Bun test verb briefly failed due to a missing overhead cooldown module and an incomplete pinned partition. The module appeared in the live worktree a few minutes later. The fleet status query still refused its stored partitions due to lockfile coherence, so the local lightweight test path supplied the verified transport and Chromium results while the managed release remained queued.

At 09:40 UTC the live release command `76414` captured sealed source `1e04fda32e9f`, with 204,021 files and a 1,925 MiB source cut. At 09:45 UTC the native descriptor emitter was compiling dependencies and still waiting for individual memory growth leases. No new Pages candidate has been promoted.
