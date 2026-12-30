# Native door admission evidence

At 19:38:46 UTC on 2026-12-29, the machine capacity ledger had live parked ticket 64548 for the mounted Norm run and live parked ticket 78164 for the broad Describe run, in arrival order. Process 78145 was the latter’s parent. Neither ticket was stale. The native door emits its waiting message before spawning the runtime, so neither request had reached graph host startup.

The shipped maximum is eight spawned runtime waiters. The queue snapshot contained eight distinct runtime PIDs: 79430, 14989, 64361, 74172, 86775, 18318, 86754 and 95780. Multiple upload requests from PID 79430 count once: the ledger counts distinct live runtime identities. The door calculates room as the configured maximum less that count, and admits parked tickets in arrival order. Queue state is transient; this is a point-in-time observation.

The memory and priority queue explain why runtime waiters remain queued, but are downstream of the parked doors. A preceding sample showed 415 MB spare above a 2457 MB floor, with priority growth requests of 963–1006 MB; the graph service status reported no running service, and lease status reported no deadlock.

Both intended jobs already target the default graph namespace. No safely removable stale ticket belonging to this work was observed, and no evidence established a launch or accounting defect. Keep both live requests and the guarded release successor; allow normal admission to proceed without duplicate requests, policy changes or interrupting other workers.
