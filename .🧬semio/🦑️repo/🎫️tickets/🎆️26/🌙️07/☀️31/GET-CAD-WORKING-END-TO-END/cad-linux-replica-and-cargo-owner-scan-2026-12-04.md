# Linux replica and Cargo owner scan

The Linux preflight reached g1-m04 after the scheduler accepted placement. The worker's first structured refusal named a g1-m13 replica cursor behind the requester's cut. A later live attestation showed g1-m04 had applied segment 25 through byte 549300 while the requester required byte 541613. The retry now compares the complete published requester and worker cuts using the same function as checkout execution.

The first version of the retry probe used an incorrect relative module path. I reproduced the error in the actual Repo runtime, corrected the import, added importer-existence checks, and retired only that watcher after confirming it had submitted nothing. The corrected probe observed a compatible executor and a fully covered cut. The subsequent signed preflight reached the worker, which then reported `pressure-warn` and declined before either test ran. There is no native Linux verdict and the browser remains gated.

The next signed watcher, session 87430, requires a covered cut, a compatible executor with a slot, and normal scheduler pressure over consecutive samples. Seven tests passed, including neutral SQLite laws for scheduler eligibility, closure custody and cut coverage. The exact live probe resolved all imports and returned scheduler and replica facts successfully.

Cargo fingerprints and held-source identities now index mounted owner roots in one pass for the reachable packages. The original owner table was scanned twice for two reachable packages. The regression passes with one scan per identity, the existing fingerprint traversal order, and a held-source digest identical to the Python oracle. The complete source suite passed nine tests and 65 assertions. A larger run completed those nine tests and the budget oracle before the warden stopped it, so there is no fresh verdict for the rest of that runner suite. The active native Engagement build started before the change.

The normal Dev CAD launcher remains live and port 6020 remains closed. Its graph service has resumed across pressure windows, with 598 reported owner checks and 393 restored checkpoints in the latest observed working set. End-to-end acceptance has yet to complete.

At 13:42:18 UTC the new watcher recorded a covered cut and normal scheduler pressure and submitted the two-file native preflight. Its worker terminal is still pending.
