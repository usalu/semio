# Native Lease Order Audit

`repo leases status --json --lang en` on 2026-12-03 reports nine font artifact / CPU picker order events from one process, PID 70834, between 2026-11-21 18:45:58 and 18:46:03 UTC. Every event has `enforced: false`. They are retained historical records, not evidence of a current repeating violation. The status has zero wait-for cycles and no current font artifact holder.

The managed native allocation unwind run captured source `f2b22408e338` on December 3 and passed four tests. Its observed delays were admission behind memory use and later shared scheduler/unit-cache waits; no evidence attributes those waits to the old font records.

The live font consumers retain a shared artifact while validating or hashing its files. The artifact reader also rechecks bounded file contents while the lease is held. A rank 3 compiler-capacity request while that rank 6 artifact is held would be an inversion, but the historical event contains no call stack or live task to identify a specific path. Altering the ordering policy or releasing the reader without proving the caller would risk masking a real lock cycle or invalidating artifact custody. No source fix is justified by this evidence alone.
