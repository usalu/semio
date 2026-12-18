# Native capacity priority and dead-owner recovery

`SEMIO_REPO_SEAL=sealed repo scheduler status` returned `Scheduler: idle` with exit 0 while the ordinary CAD graph was active. It used the authenticated stored command route. A second command addressed the prior, already-ended CAD tooling request, so it had no current job to change. Its exit 1 exposed a real native lock failure in `updateTopMarksV1`: the caller supplied no lock mode. The same issue was present in the gate's dead-writer cleanup.

Both operations now request the existing explicit exclusive physical lease. The authored neutral priority vector and SQLite oracle exercise repeated marks, preservation of a different owner, removal and ordering. The existing real dead-owner case launches a disposable child, verifies its stale lock is removed, and checks that the next live owner can acquire the writer. Each issue was reproduced as a red test first. The corrected focused native run reported 2 tests passed and 18 assertions.

The currently promoted command bundle predates these two lock corrections. The source change is exercised through the real native lock backend in the focused tests. No active scheduler request was modified by these checks.

The inactive-overlay collector had a third missing lock mode. Its existing native test first reproduced the request error, then passed with the exclusive mode. The same run exercised the repaired current per-entry background refresh claim and kept stored-only paths separate. The combined storage and refresh run passed 7 tests with 100 assertions.
