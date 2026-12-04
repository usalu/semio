# Snapshot Lease Generations

The ordinary installed Assistant test previously exited after the base snapshot lock exhausted its 120-second wait. The base lock was free at the next observation, so the declared installed test was started again. The new run has acquired graph capacity and is scanning its owner slice. It has not exercised the installed protocol yet.

A separate real lease regression reproduced two issues in the physical lock implementation. A second call to an old release removed a newly acquired lock with the same owner PID. An outer release also let an exclusive contender take the lock while reentrant work still needed the lane. The original process ID alone did not identify a lease generation.

Each newly acquired lock now publishes a random generation beside its PID in the same directory rename. A release applies once to its own generation. Local reentrant holders retain that generation until their last release. Stale observation and reclaim also compare the generation. The persisted owner PID continues to support observation by running callers.

The independent Python oracle now checks Windows liveness through a read-only wait on a process handle. Calling Python's Windows signal API with zero had caused the test runner to cancel while probing a live parent. The full suite now exits 0 with 10 tests and 35 assertions, covering physical acquisition races, dead-owner reclaim, reentrant ownership, and an independent Python model of the language-neutral generation fixture.

The active Assistant retry still needs an installed protocol result. The generation regression does not establish that the earlier base-lock timeout was caused by PID reuse or an obsolete release.

## Process identity and Linux verification

A third regression gave the lock a live PID and an earlier process creation time. The old check reported the lane occupied. A new lease now records the exact process creation time alongside the PID and generation, and owner lookup and reclamation use the shared process-identity reader. Once a stale owner is displaced, the new lease publishes the current process creation time. Existing PID records without valid creation evidence are treated conservatively while the process table still contains the PID.

The full suite passed on Windows and native Ubuntu under WSL, with 11 tests and 38 assertions on each. The native repo launcher is bound to the existing isolated mount. A read-only bind of the identity source directory bypassed the overlay's `ENODATA` error for that file. The initial Linux test caught a simulated takeover whose fixture changed the PID alone. The fixture now also captures the successor's creation time. Physical acquisition and reclaim races passed on both hosts.

The active managed emitter is still reading retained build records. The installed Assistant retry is scanning its graph slice. The fresh WFC and ordinary native renderer releases are still outstanding.

## Named checkout-step ownership

A real checkout capture recorded a frozen generation for a step, then the regression supplied the same PID with the earlier owner's process start and changed the live source. The original implementation reused the frozen generation. The step record now binds PID and start time, and publishes them atomically with the snapshot ID. A caller without verified process identity captures fresh sources. The callback validates the canonical ID before resolving the snapshot path. The regression passed and an independent Python digest matched the newly captured bytes. Ajv validated the step record's authored schema.

The full Windows checkout suite passed 16 tests and 127 assertions. One POSIX reflink check was skipped. The original full run exposed Windows-only fixture assumptions about literal junction targets, executable bits, path separators, read-only files, and Cargo's drive-letter dep-info. The fixture now uses native paths and the existing dep-info parser. The actual Rust compile in an isolated snapshot passed while the live sources were rewritten.

The normal native renderer graph owner has been admitted again in its existing restart chain. The WFC linker and fresh-output acceptance watcher remain live. The managed descriptor build continues reading retained build records.

The full checkout suite now also passed on native Ubuntu under WSL with 17 tests and 139 assertions, including the real compile against frozen sources. The isolated Linux mount used read-only binds for the repository-installed pure-JavaScript Ajv oracle and its four dependencies. The Windows rerun passed 16 tests and 127 assertions, with the POSIX reflink check skipped. The last fixture correction sorted the actual directory entries before comparing their set of IDs.

## Live-owner polling on 3 December 2026

A real Hub XLSX run completed native descriptor compilation, reached the typed stale-graph retry, and then exhausted the 120-second persistent snapshot base lock. The new physical regression planted an independently identified live foreign owner, reset the base directory timestamp, and measured the timestamp after three refused acquisitions. Bun and Python agreed on the observed NTFS timestamp. The original implementation moved it because each failed attempt created and removed a temporary lease directory.

Acquisition now checks the incumbent before staging a new generation. A live foreign owner returns busy without touching the parent directory. The post-rename race check, stale generation reclamation and reentrant behavior still use the existing paths. Windows lease and advance suites passed 30 tests and 127 assertions. Native Ubuntu WSL passed all 12 lease tests with 44 assertions, including the independent Python observation. This verifies read-only contention behavior and leaves the lock deadline policy in place.
