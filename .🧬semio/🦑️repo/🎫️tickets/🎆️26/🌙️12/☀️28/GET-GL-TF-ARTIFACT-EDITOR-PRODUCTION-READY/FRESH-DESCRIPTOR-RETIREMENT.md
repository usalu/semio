# Fresh descriptor producer retirement check

Observed 2027-01-01 08:00–08:02 UTC.

- The Darwin process-group probe found group 38004 absent and no sampled process with PID, PPID, or process group 38004. This does not exclude descendants that escaped or were reparented into another group.
- The repository lease snapshot showed no current holders for the old producer PID 38004 or identified old descendant 38798, and no lock waiters, wait-for edges, or cycles. The fresh descriptor producer PID 79468 and child 20410 held current leases; the child's phase was compiler-writer headroom. This is a point-in-time registry observation, not a claim about all operating-system locks or future contention.
- At 08:02:35 the fresh descriptor log remained in components:describe and neither that log nor the stage-bound log exposed a new cut identity. Consequently the corrected file cannot yet be verified against a new immutable cut.
- The live window-kits media Rust file SHA-256 was 100ab2e00c39ea1013f593971ee854bb1dee1ffbb7ff8c58e0f3fa4e7d4fc875. Line 100 uses `ActionId::try_v1(&resource.controller_id, semio_framework::EXPORT_PLAYBACK_FILE_ACTION_ID)`. This establishes only the live source, not cut inclusion or compilation success.

No jobs were started and no process, lease, or source was modified for this check.
