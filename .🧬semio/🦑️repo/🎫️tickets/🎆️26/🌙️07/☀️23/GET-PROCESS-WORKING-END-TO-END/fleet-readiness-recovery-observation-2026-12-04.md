# Fleet Readiness Recovery Observation

The signed operation catalogue permits `repo fleet run --on=g1-m04 tools setup all`, with the tools capability and a default 2 GiB and 7,200-second budget. The worker requires replica readiness before spawning. This operation runs tool setup, not the readiness supervisor workspace stage; concurrent execution would overlap the supervisor and shared stores. It is not established to advance the native acceptance workspace filter. No remote action was launched.

At fleet report timestamp 1796385017039, Linux g1-m04 was ready with record age 14 seconds and heartbeat age 17 seconds, but its readiness supervisor PID 176112 reported background refresh of tools stage 4/5. Its current published tail recorded 204,385 free inodes against a need for 458,446; dependency-generations completed at 204,379, cargo-incremental at 204,379, and tool-generations at 204,269. A fresh worker memory tree included that supervisor and its child `repo cache gc --area=graph-inference`, establishing that recovery work was active. The reported memory warden was guard with hold, 9,925 MB available and 8,121 MB swap used. This does not establish that available RAM caused the inode shortfall.

Windows g1-m05 was silent with dependencies stage 3/5 and a readiness record 10,801 seconds old despite a recent independent heartbeat. The previous installer audit reports a 300-second no-observed-change stop; the record does not establish the present stuck child or a signed readiness-reload operation.

The existing signed dry-run result 5b8a5e7c8b60 on g1-m04 covered unit-cache, overlays and leaked-images and reported zero bytes. Fleet collection reports bytes, not verified reclaimable inode counts. Dependency generations are not a fleet collection class, and the existing audit documents that fleet pickup and readiness inode recovery lack shared admission. A new dry-run would create a request and compete with the ongoing sweep; its lack of interference is unproven. No collection was requested.

The native acceptance supervisor requires platform match, ready liveness, and completed workspace stage. Both current records fail that exact filter. These are point-in-time observations; the worker-owned refresh can progress independently.

## Inode threshold provenance

The current-source owner is readiness `readyDiskNeedV1` and `readyInodeGuardNeedV1` in `🚦️ready/🟦️.ts:203–221`. The current sidecar-code record identifies the ready role as current. The worker timing record contains a tools interruption with origin g1-m04, device 66312, total 5,966,400, baseline free 222,221, guard free 7,998 and guard floor 15,000. For the identity-matched latest guard, the policy computes `ceil((222221 - 7998 + 15000) * 2) = 458446`, bounded by 25% of total. It takes the maximum of this and the ordinary tools requirement of 150,000. This is guarded device-wide net change with a safety factor, not a counted dependency tree or measured amount that the next setup must consume. The low free-inode stop is real, but concurrent writers or repeated trees cannot be attributed from the witness; overcount remains a hypothesis.

The guard invariants validate origin, stage, digest, device and total, require a decrease below the floor, and invalidate older guard evidence following a successful run. Focused coverage lives in `🚦️ready/🧪️tests/🧮️inode-admission/🟦️.ts`; `🚦️ready/🧪️tests/🧾️stage-completion/🟦️.ts` checks launch and adopted witness custody, and `🚦️ready/🧪️tests/🧮️early-admission/🟦️.ts` checks share limits and bounded sweep behavior. No tests or modifications to this owner were performed.

## Local verification of the deployed policy model

The focused inode admission, stage completion and early admission suites passed locally with 18 tests and 356 assertions. Coverage included an independent Python model, independent JSON Schema validation, a physical guard stop carried across supervisor handoff and bounded cache collection. This verifies the current workspace implementation of the readiness policy. The remote worker inode budget and signed test verdicts remain pending.
