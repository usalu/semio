# Site deployment review

- Deployment stages under the ticket generated directory and renames into the sibling Pages checkout. If those directories are on different filesystems, rename fails with EXDEV; the cross-platform contract does not guarantee a common volume. Rollback uses the same cross-volume rename.
- Abrupt process termination after any move bypasses rollback and leaves deploy-lock and potentially a partial checkout; subsequent attempts fail at mkdir until manual recovery. Existing tests simulate a catchable exception, not termination or recovery.
- Tests do not exercise different filesystem volumes, interrupted rollback, or first-deployment mismatched CNAME. Current test fixture covers matching CNAME, README and .git, stale managed outputs, collisions and ordinary rollback.

## Recheck

The revised transaction copies across filesystem boundaries, journals each destination before mutation, validates backup bytes, and retains the lock and backup on rollback failure. Static review found no additional definite defect. The claimed interruption and concurrent-recovery tests should be confirmed by their run; hard power loss durability (fsync) and external writers remain unverified.

The later test run passed all seven deployment cases, including recovery after an interrupted recovery claim and first deployment with a CRLF CNAME. Using the full served Note prototype inventory, the longest prepared path was 250 characters and the longest backup path was 252 characters under the current workspace. The real Pages checkout was inspected and remained clean.

## Recovery owner after failed restoration

Static review of `📦️site-deploy.mjs::lockCheckout` found a recovery-liveness defect. After a later publisher claims a dead deployment owner, it writes its own PID and token to `owner.json` before `restoreCheckout`. If restoration throws, for example on backup verification or a destination I/O failure, `lockCheckout` exits before `deploySite` enters its cleanup scope. The backup and journal are retained, but `owner.json` now names a live process that is no longer performing recovery. A subsequent publisher while that process remains alive is rejected as already running. A retained PID reused by another process can also delay recovery. This is separate from atomic visibility and power-loss durability.

The narrow remedy is a scoped, fenced recovery claim whose failure releases or marks that recovery attempt retryable while preserving the original journal and backup; concurrent publishers must still be excluded. Extend `🧪️site-deploy.test.mjs` with a deterministic restoration failure followed by a retry in the same live process, verifying the old inventory and new offline-worker entry are restored or removed correctly and unmanaged `.git` and `README.md` remain intact. Existing tests cover injected deployment failure and an interrupted recovery claim followed by successful restoration, not this failed-restoration retry. No deployment, build or source edit was run.

## Recovery claim release

The deploy transaction now retains its exclusive recovery marker while restoration runs. If restoration fails, it removes only its own marker while its live owner still excludes contenders, restores the previous owner record, and retains the journal and backup for a later retry; a release failure is surfaced alongside the recovery error. Existing recovery marker chains remain intact. A language-neutral fixture drives a terminated deployment that installed a new offline worker, corrupts the backup to force recovery refusal, repairs it, and retries in the same live process. The retry restores the previous inventory, removes the new worker, and preserves `.git` and `README.md`.

The focused Node deployment suite passed all 11 tests in `20261228T014009398Z-73108-vlhbp8`; an independent AJV fixture validator passed in `20261228T014020613Z-73507-nhpk5q`. Existing concurrent-publisher and interrupted-claim tests remain green. No live Pages deployment or build was run. A failure while releasing the claim is explicitly reported and requires recovery of the retained lock; this test does not establish power-loss durability.

### Recovery release ordering correction

The prior paragraph describing removal before owner restoration is superseded. On restoration failure after publishing the recovery owner, the transaction now restores the prior owner while its recovery marker is still held, and removes that marker last. If the initial atomic owner publication fails, the previous owner was not replaced: it removes only its own marker and does not rewrite the owner. A failure during release retains the marker and reports both errors, preserving exclusion and backup but requiring later recovery. The focused regression now also forces the initial owner write to fail with a directory at its temporary path, verifies the prior owner and marker state, removes that obstruction, and proceeds through failed-restoration retry. All 11 Node deployment tests passed in `20261228T014131718Z-77307-kdv7bt`. No Pages checkout was changed.

### Failed initial rollback and recovery cleanup

After an installation and rollback both fail, the transaction now preserves its journal and backup and publishes an explicit `recoverable` owner state only after rollback writes have stopped. Recovery uses the existing exclusive marker chain; a concurrent active transaction still rejects a contender. If publishing that state fails, all errors are retained and ownership remains held rather than fabricating a dead PID.

After a recovered checkout is restored, the transaction writes its committed marker before retiring the old work files, removes that marker last, and makes its owner recoverable if retirement fails. A later same-process recovery can therefore finish cleanup even if the backup was already removed. A deterministic fixture test causes installation and rollback failure, repairs the backup, injects a recovery cleanup failure, retries in the same live process, and verifies the previous site, absent new offline worker, `.git` and README. The focused Node deployment suite passed all 12 tests in `20261228T014820415Z-95596-dempl8`. No live Pages mutation or build was run.
