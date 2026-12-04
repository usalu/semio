# Worker readiness under a slow fleet store

A public query for the enrolled Windows worker initially returned “Unknown origin” after 20.5 seconds. The readiness owner could see all 16 worker records, including the requested worker. Instrumentation showed the collector declared its five-second deadline after 12.5 seconds of elapsed time. The workers reader first published its readiness data at 14.9 seconds because it waited for optional identity, partition, collection and access records.

The workers reader now publishes the physical readiness records before enriching them. It checks cancellation before the subsequent phases and returns the last published facts. If none of the origin sources can establish whether an origin exists, the command now distinguishes an incomplete collection from a completed lookup. The focused real-reader cancellation test and incomplete-origin test both failed first. The corrected fleet suite passed 43 tests and 6,145 assertions including schema checks.

The same public command then returned the Windows worker, its tools stage, the disk-guard refusal and the recorded attempt count. Filesystem calls from other readers can still delay the TypeScript event loop beyond the configured deadline. [Reader instrumentation](verify-worker-observations.mjs)

The canonical scoped typecheck was stopped twice by the host. A separate run of the installed native TypeScript 7.0.2 compiler (the public typecheck currently selects TypeScript 5.9.3), limited to one operating-system thread and a 384 MiB Go heap target, checked all five changed files and their imports. It found one widened fixture discriminant. After typing the fixture as a fleet report, the compiler exited successfully with zero diagnostics.

The pinned TypeScript 5.9.3 compiler also checked the same five inputs and their imported sources with zero diagnostics in 2.52 seconds, using a 640 MiB Node heap limit.
