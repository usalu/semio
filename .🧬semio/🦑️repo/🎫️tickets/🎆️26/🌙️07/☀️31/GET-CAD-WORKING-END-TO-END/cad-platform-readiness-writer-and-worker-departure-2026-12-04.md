# CAD platform readiness writer and worker departure

## Windows

The g1-m05 dependency stage still has no ready publication. Its launcher wrote a new ready-wedge record at 14:26 UTC. That record identifies supervisor PID 57596, 58 missing beats across 1,758 seconds, a responsive store and a live loop. It records that the launcher requested SIGTERM and handover. The older ready record is still false and owned by PID 64332. The native Windows watcher remains in readiness admission. No Windows test ran.

The readiness writer used to wait for deletion of a private temporary path even when a timed-out attempt had never started publishing. A hung cleanup could indefinitely delay the latest pending ready record. The fix lets an expired private attempt clean up separately after its pending operation returns. Its expired flag blocks any late rename or direct fallback. An attempt that has started publishing retains the ordered cleanup barrier, since it can still affect the destination.

The regression was red with controlled stalled write and cleanup ports. It became green after the production change, and all eight store-writer tests passed with 33 assertions. SQLite independently determined the newest value in the late completion case. The test also verified the old temporary file is cleaned up and the result does not revert. The scoped diff check passed. The Windows launcher failure is compatible with this defect. The live record does not identify which filesystem call wedged, and deployment of the fix on g1-m05 is still unverified.

## Linux

The worker accepted the signed two-file preflight, then the scheduler returned a terminal unavailable fault identifying the departure of executor ueli-workstation-lin-1-386800. The local Repo launcher exited 2. There were no named test or browser verdicts. The predecessor receipt, acceptance line, terminal and process absence were verified before a single replacement was armed.

Replacement watcher 29589 is live. It made an authenticated cache probe and found 10,641,746,165 free bytes, exactly equal to reserve at that sample. No new submission has taken place. It will require fresh capacity, newer accepted writes and two compatible, healthy observations of the covered Linux replica before submitting.

## Other gates

Dev wrapper 50156, original launcher 52362 and observer 13702 remain active, with no HTTP listener at 6020. An inventory worker again exited after an external signal and the resident continued with a retry. The exact TypeScript run reached graph planning but now waits for its 2,048 MB graph grant. Paid remains in the ordinary native runner, and Stdio and authenticated Hub retain their existing priority order.
