# Isolated build test image teardown (blocker g1-server-1119)

## Cause
- `registerIsolatedBuildTestV1` ran the child `bun test` with the parent's artifact directory, so images the child created lay in a shared tree and nothing owned their end. In the settled branch the original is poisoned by the expected rejection, `retireNativePlatformStorageV1` is refused ("admission closed"), the image stays attached and `rmSync(parent)` fails with EBUSY (replacing the test's own result, or leaving a stale mount after the process ended).

## Fix (`🧪️testing/📥️invocation`)
- New module `🧹️teardown` (`🟦️.ts`, `🧬️schema/🔣️.json` with EN/DE texts):
  - `createIsolatedTestScratchV1`: private scratch per isolated child (below the parent's artifact dir, else the temp dir); passed to the child as `SEMIO_TEST_ARTIFACT_DIR`, so every image the child creates lies below it.
  - `retireIsolatedTestImagesV1(scratch)`: after the child settled, whatever the outcome, lists the attached images below the scratch, detaches nested first through the guarded `detachDiskImageV1` with `force: "always"` (mount bound to the exact backing path and the scratch root; protected and foreign images are refused by that guard), up to 3 rounds; removes the scratch only when nothing stays attached; never throws and returns detached, survivors and failures.
  - `isolatedTeardownFindingV1` (bilingual finding), `withSecondaryFindingV1` (appends the finding to the primary error's message, same error object, so it is never replaced), `isolatedScratchSentinelV1`.
- Harness (`registerIsolatedBuildTestV1`): primary result of the child is computed first; teardown runs after it; a finding is attached as secondary finding to a failing primary, and fails the test only when the primary passed.
- Sentinel: `afterAll` of the receiver (`holdBuildTestReceiverV1`) re-scans every scratch handed out in this process and fails the file naming survivors.

## Tests
`🧹️teardown/🧪️tests/🟦️.ts` (8 pass, real hdiutil on macOS, 6 s) with `🔣️.json` vectors (EN/DE findings):
- vectors, secondary finding keeps the primary error object, a refused detach / faulty roster is reported not thrown, sentinel naming;
- real image: created and attached with `hdiutil`, a process holds the mount (`sleep` cwd), the backing file is deleted (stale path), `rmSync` of the parent throws (EBUSY); the teardown detaches it, nothing survives, scratch removed. Oracle: plain `hdiutil info` text (independent of our plist reader);
- file sentinel: no image below any test parent of the file survives (also checked in `afterAll`).
- `capacity/🧪️tests/🟦️.ts -t ENOSPC` (isolated, real image): pass, 128 s, no image left.
- `📥️invocation/🧪️tests/🟦️.ts`: 14 pass / 3 fail, identical to the baseline of HEAD's `🟦️.ts` (checked in a temporary sibling copy, removed): failures are pre-existing (declared birth artifacts directory still exists, receiver child cases).

## Image counts (`hdiutil info`, images under a test temp dir)
- Before: 0 of 6 attached (2 system simulator runtimes, 2 under `~/.l/`, 2 under `.cache/b/`; all left alone).
- After: 0 of 6. Nothing had to be detached by hand.

## Not done
- The test files' own `rmSync(parent)` EBUSY tolerance stays (the harness now owns the image end); no `repo typecheck` run.
- Non-isolated tests keep their sandbox-dispose detach (g1-server-1054).
