# "Existing mounted Native image required" on g1-m21

Paths relative to `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/` (S) unless stated.

## Cause
`openPersistentNativeImageBodyV1` (S/🧹️cleanup/🎛️command/🟦️.ts) opened with `existingOnly:"mounted"` throws a bare `Error("Existing mounted Native image required")` when `inspectPersistentReceiver` returns anything but `mounted`. `"mounted"` is the strict observer mode: it neither heals boot state nor remounts. `inactive` (verified published backing, not attached; after reboot or a detach) and `absent` were indistinguishable and the bare error became "Internal error (reference ccda40d7)".

Callers of `openExisting(..., "mounted")` (all end in that throw):
1. `withNativePlatformExistingImageReadV1` (S/🌐️platform): strict leases read (`withExistingRepositoryStrictCommandLeasesV1`), Products reads, and the compiler preflight read of the rust image.
2. `withNativePlatformFundedDarwinExistingReadV1` (S/🌐️platform): host-commitment recovery of the funded compiler parent and lane (`withAdoptedDarwinCompilerChildV1`, `withRecoveredDarwinHostCommitmentV1`).
3. `openRepositoryCachePartitionAttemptV1` (budget/📥️opening/🟦️.ts) for the dedicated Darwin rust partition: opened `"mounted"` with no fallback, so an inactive rust image failed for ever.
4. `openExistingParentV1` (enforcement/🏗️compiler/🍎️substrate/🌱️partition/🟦️.ts): the only caller with a fallback to `"maintenance"`, matched on the English message text.

m21 native stage: `publishProcessMatrixReadinessV1` captures the source (`build:source-admission`) and then `requireExistingRepositoryCompilerV1` (preflight.ts, required=true), which goes through callers 1 and 2. Nothing in that stage mounts the images, so after a reboot or detach the strict read refused on every attempt (231 attempts). All five cache volumes were mounted when I queried m21 (fleet_mesh status), so the failing image is the funded compiler lane (parent or child; no mount of it is listed) or a volume that was inactive at the attempt; the cause of the error is the same either way, and the log carries only one frame, so the exact image directory was not recoverable (this is what the new typed refusal now names).

"maintenance" is the correct mode for repair: it takes the exclusive writer under existing-only lease rules (never creates lease rows), runs boot heal and stranded recovery, verifies the receipt/backing pair, mounts the inactive backing, creates nothing and refuses an absent image.

## Fix
- New `S/🧹️cleanup/🎛️command/🪫️unmounted/` (schema `🧬️schema/🔣️.json`, module `🟦️.ts`, tests `🧪️tests/`): pure `decideNativeExistingOpenV1({request,state})` (`use` | `remount` | `refuse`; remount only for a verified inactive image when remounting was requested, an absent image always refuses), typed refusal `refuseNativeExistingImageNotMountedV1(directory,state)` (RepoError code `refused`, keys `storage.existing-native-image-inactive|absent`, EN and DE text naming the directory and the observed state), `nativeExistingImageNotMountedStateV1(error)` (matches by key, not message) and `openNativeExistingRemountingV1(open)`: strict open, on typed `inactive` a maintenance open that is closed again (the image stays mounted), then the strict open observes it attached; everything else propagates unchanged.
- `S/🧹️cleanup/🎛️command/🟦️.ts`: the throw is the typed refusal; new `openPersistentNativeExistingImageRemountingV1`.
- `S/🌐️platform/🟦️.ts`: new `openRemountedExistingNativePlatformImageV1`; both strict readers remount first (the maintenance open drops `existingLeaseOnly` and `leaseNamespaceFence`, which forbid a writer); docstrings updated.
- `enforcement/🏗️compiler/🍎️substrate/🌱️partition/🟦️.ts`: `openExistingParentV1` uses the remounting open (no message matching).
- `enforcement/📦️budget/📥️opening/🟦️.ts`: dedicated rust opens remounting.
- `native-build/📖️texts/🔣️.json`: two new keys (EN, DE).
- Tests updated to the new route: `opening/🧪️tests/existing-selection.test.ts`, `opening/🧪️tests/🍎️compiler-placement/` (inactive-darwin now accepted after remount).

## Tests
- New `S/🧹️cleanup/🎛️command/🪫️unmounted/🧪️tests/🟦️.ts` (+ `🔣️.json` corpus): verdict vectors against schema, independent SQLite oracle and implementation; typed refusal in EN/DE with directory and state; remount sequence `mounted, maintenance, close, mounted` for inactive, no remount for absent and other errors. 3 pass.
- existing-mounted, torn receiver, existing-selection, compiler-placement: pass (17 in the six-file run).
- `S/🧹️cleanup/📥️receiver/🧪️tests/📎️existing/🟦️.ts` (uncommitted edits by another agent) fails 2 tests with "Existing active directory partition required" from `🧱️fixed`, unrelated to this change (maintenance open of an absent directory partition on this host).
- Not run: full typecheck; no on-host verification on m21 (needs the new binary rolled out).

## Follow-up (m21 02:38): helper ran, remount still failed
m21 printed the remounting line and then `First failure: refused ... existing-native-image-inactive {"directory":"/Users/ueli/.l/3f08/x/p"}` with the consequence "Original process admission closed". `x/p` is the funded compiler parent, reached through `withNativePlatformFundedDarwinExistingReadV1`, which did go through the helper. The helper's design was wrong, not the wiring: it threw the strict refusal inside the admitted operation and then retried under the same control. A refusal thrown inside an admitted operation records the first failure and closes the process admission, so the maintenance open that followed was refused as a consequence, and the first refusal surfaced. (The same effect fails an isolated test as soon as a strict refusal is thrown in it; reproduced.)

Fix: no throw-and-retry. A third existing mode `remounting` (command/🟦️.ts, platform `openExistingNativePlatformImageV1`, backend contract, directory-partition backend) runs the strict observation under the shared custody and, on a verified inactive image, says the remounting line, releases the shared guard and continues into the existing writer phase (existing-only lease rows, boot heal and stranded recovery only under the exclusive writer) inside the same operation. Absent still refuses typed. `openNativeExistingRemountingV1` is now the single `open("remounting")` call; the detach-detection branch and the key `existing-native-image-remounted-detached` were removed; platform strict readers, dedicated rust open and `openExistingParentV1` use it unchanged. The options are no longer stripped.

Tests: new real-image test `🪫️unmounted/🧪️tests/remount.test.ts` (born image, detach, remounting open mounts it with no refusal, still mounted after close, strict open then observes it, remounting an attached image is a no-op); unit tests rewritten (single route, source order of refusal/say/release). 16 pass in the five related files, real-image test 1 pass.

Verification on m21: its ready.json at 20:25 still showed attempt 406, `waiting`, lastFailure from the old snapshot (02:38 text); the next attempt after the replica applies this change must show no `existing-native-image-inactive` line and move past source admission. Not yet observed.
