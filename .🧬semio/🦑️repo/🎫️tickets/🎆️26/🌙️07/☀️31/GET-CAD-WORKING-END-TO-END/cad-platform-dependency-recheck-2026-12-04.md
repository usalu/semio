# CAD platform dependency recheck

The published Windows readiness timing marks dependency attempt 199 as timed out, with the last counted activity at `javascript-preserving-source:326`. Attempt 200's latest observed dependency output reported 1,153 seconds in source capture after walking 208 files. Its readiness record was stale at the sampled time. The earlier attempts and current record do not give a new Windows preflight or browser verdict.

The dependency preservation reader already reported its initial endpoint scan. The physical replay of ancestors, parents and endpoints used synchronous metadata checks with no progress checkpoint. The reader now publishes a distinct monotonic exclusive count for successful rechecks and yields every declared progress batch. Its maximum is 73,728 checks, from 65,536 ancestors and up to 4,096 parents and 4,096 endpoints. The tool setup watchdog and process progress routing recognize that signal. Existing metadata comparisons and failure checks still run.

The production reader fixture passed with 1,399 assertions, the tool preparation watchdog passed 15 tests with 189 assertions, and the invocation progress suite passed 26 tests with 1,336 assertions. The first attempt to run the reader fixture before the fix was killed by the local warden. A Windows retry has yet to confirm whether the replay explains the repeated remote stall.

Linux g1-m04's tools stage reported 194,768 free inodes against its 458,446 requirement. The worker's collectors are still active. Neither Linux nor Windows has submitted the browser gate.

A follow-up read of all 18 fleet origin records found only one Linux worker and one Windows worker, with neither ready. Linux published a fresh tools-stage record with 194,481 free inodes against 458,446 required. Windows attempt 200 still showed its older source-capture activity, with no newer readiness record. The current native preflight and browser waiters remain the owners for both platforms.

The schema-backed preservation fixture now cancels the real reader on the first issued replay progress event. It preserves the exact cancellation reason and emits no second replay checkpoint. The two focused reader tests passed with 1,491 assertions. Windows readiness is still awaiting a current worker execution result.

A fresh signed Repo fleet collection dry run `5b8a5e7c8b60` finished on Linux g1-m04. It found zero bytes eligible across unit-cache, overlay, and leaked-image classes and retained the protected overlay. No remote deletion was requested. The ready-stage inode gate remains open.

The native worker census again found one Linux and one Windows provider. Linux published a current tools-stage readiness owner PID 13123. The sidecar record dated 2026-12-04T09:59:51.298Z marks the ready role current. Its active bootstrap collector is still enforcing 458,446 free inodes and its latest sampled value is unavailable in the readiness tail. The named dependency-generation and Cargo incremental collectors reported no change at 207,136 free inodes. The earlier finite signed preview is distinct from this active local bootstrap collection.

Windows replication published an attestation at 2026-12-04T09:59:33.210Z, and the origin head and convergence records also advanced. The separate readiness record still belongs to dependencies attempt 200, PID 73716, last updated 2026-12-04T08:50:12.003Z. The warden publication is stale as well. This establishes live replication without a new readiness result. The old ready-wedge event identifies another PID, so it cannot establish that the current readiness process was retired. The checked-in launcher has a local heartbeat and status watchdog, but its source does not prove which local condition applies to that remote PID.

Both existing native preflight and browser waiters were live. No new browser operation was submitted. Dev HTTP on port 6020 reported ECONNREFUSED.

Later in the same Linux tools attempt, the automatic sequence reported 207,144 free inodes against 458,446 required through the read-verdict, run-record, overlay, source-snapshot, and leaked-image checks. The compile-cache collector then entered.

A unique signed Windows overlays dry-run waited 30 seconds and exited 2. The signed request was `39f3716ee37b`, target `g1-m05`. The client reported `timeout` and the request remained `requested` with no signed result at return. It tested the worker operations channel independently from a fresh replica attestation. It requested no deletion. The host OS also showed Dev and authenticated Hub stopped, with warden pause records matching their exact PIDs 52362 and 75291 at the same timestamp. The original owner handles remained live across a 45-second poll. Dev port 6020 reported ECONNREFUSED.


## Source of the Linux tools-stage inode requirement

The last guarded Linux tools attempt recorded 222,221 free inodes at build entry, 7,998 at interruption, and a 15,000-inode floor. The stage evidence records 214,223 net inode growth. The current tool-stage calculation doubles the observed drain plus floor, producing exactly 458,446. It validates origin, stage, plan-stage digest, physical device, and volume inode total. The public readiness record also contains its whole-plan digest, which is a different field from the stored stage digest.

The active tools-stage collectors were still below 207,000 free inodes in the latest detailed tail. The current build gate has stronger, device-bound evidence than the 150,000 nominal declaration. Its remaining work is independent of eliminating duplicate graph memory reservations. A long-term improvement would meter transient inode demand by admitted generation and verified reusable directory entries, so unrelated writers are excluded from the observed drawdown while the physical guard stays in force.

Linux currently reports waiting in tools and Windows still reports attempt 200 in dependencies with its older readiness timestamp. Stdio remains live on immutable source while waiting for local memory. Dev port 6020 reported ECONNREFUSED.
