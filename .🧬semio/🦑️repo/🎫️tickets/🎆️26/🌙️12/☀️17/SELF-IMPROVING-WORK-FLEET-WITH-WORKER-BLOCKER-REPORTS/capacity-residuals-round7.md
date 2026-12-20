# Capacity residuals, round 7

## 1. "Rust cache envelope disagrees with repository total budget"

### Root cause (two layers)
1. `repositoryCacheBudgetV1` kept the declared capacity when the host-fitted candidate failed budget validation (`catch{}`), while `repositoryStrictStorageV1` always used the pinned capacity.
2. Found while reproducing: for an unborn image the pinned capacity is sampled from the live free bytes of the host, and the budget and the strict storage each took their own sample. The error reproduced once more at `capacity/tests` line 26 after layer 1 was fixed (phase run of the ENOSPC test, unpinned host).

### Fix
- `📦️budget/🟦️.ts`: new private `repositoryPartitionEnvelopeV1(root,id)` (capacity, total-budget delta, candidate; a refused candidate falls back to the declaration as a whole) and exported `repositoryPartitionCapacityV1(workspace,id)`. The budget loop uses the envelope; the rust sample is handed to the strict storage.
- `🔒️enforcement/🟦️.ts`: `repositoryStrictStorageV1(workspace, rustCapacityBytes?)` takes the capacity from the one function, or the sample the budget already took. The duplicated `pinnedCapacityV1` call and the budget-policy imports are gone there.
- Tests (`📦️budget/🧪️tests/host-share.test.ts`, 3 pass): a receipt pinning 100 GiB (refused by the budget schema, max 96 GiB) leaves budget and strict storage on the same declared capacity; the strict storage takes the handed sample.
- `repo test-file` of `♻️pressure/🟦️.ts`: 1 passed (the first attempt hit "live tree cannot be promoted", exit 75; the retry promoted the sealed snapshot and ran, exit 0).
- Also green: `⏳️declared-wait` 12, `🪢️borrowing` 6, `host-fit` 3.

## 2. Second writer of exhausted headroom

### Findings (instrumented run, timestamps in the child)
- The test body takes about 7 s in total. The refusal of the second writer arrives about 1.4 s after it was started, then `release()`. The 136-160 s is not a wait.
- Code fault found: the declared `maximumWaitMilliseconds` bounded only the sleeps between attempts. The queued exclusive lease acquisition (`acquireQueuedResourceLease` in `withCompilerWriterCustodyV1`) ignored it, so a writer queued behind a holder that outlasts the declared wait stayed queued (up to the control deadline), not refused. The wait budget itself was bounded and relief/reclaim does not re-arm it (the loop's start time and the budget are fixed); nothing leaked.
- Fix (`🏗️compiler/📏️capacity/🟦️.ts`): the attempt receives the remaining declared wait; `withCompilerWriterCustodyV1` passes `maximumWaitMilliseconds` as `timeoutMs` to the queued lease; `withCompilerInitialHeadroomV1` turns a custody timeout before entering the body into `admitted:false` with the observed free bytes, so the existing loop refuses with the "initial headroom" message after the declared wait, while the first writer still holds custody. A timeout inside the body is rethrown.
- Test: the refusal is now awaited before `release()` (10 s guard) and asserts the second writer never entered.

### Why the test still failed (and what changed)
The failure was not the writer: the callback ended in `rmSync(parent)` -> `EBUSY` because the hdiutil image (`i/m`) was still attached (lsof empty). In the settled branch the original is already poisoned by the expected rejection, so `retireNativePlatformStorageV1` is refused ("admission closed") and the image stays mounted; the `EBUSY` replaced the declared primary rejection. The ENOSPC test (phase 2) failed identically before my change (155 s), so this is the shared settled-branch cleanup, not the writer.
Test fix (outdated assumption that the settled branch can always delete the parent): the settled branch now tries the normal retirement, tolerates "admission closed", and tolerates `EBUSY` of the remove. Result: the isolated test passes alone by explicit path (`-t ... --timeout 600000`, 93 s).

## Residuals
- A poisoned original cannot detach the test image, so each settled isolated test leaves one mounted scratch image behind (19 stale mounts under `.cache/scratch` from today's runs, all of dead pids; I detached them with `hdiutil detach`). Closing it needs the process-end teardown of the build-test receiver to retire leftover native images, in the harness (`🧪️testing/📥️invocation`), not the test. Not started.
- Phase 2 (ENOSPC) test shares the settled-branch fix; I did not re-run it after the fix.
- No `repo typecheck` run for the touched files.
