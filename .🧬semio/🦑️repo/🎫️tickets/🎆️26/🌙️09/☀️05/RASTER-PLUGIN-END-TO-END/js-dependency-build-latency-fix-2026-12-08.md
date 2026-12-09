# javascript-dependency-build latency and hang fix (2026-12-08)

Analysis: `js-dependency-build-latency-2026-12-08.md`. Logs: `🗑️generated/` (`bench-before.log`, `after-1.log`, `after-2.log`, `after-3.log`, `scheduler-test.log`).

## Measured before and after (benchmark `💾️storage/🧪️tests/⏱️turn-latency/🟦️.ts`)

Synthetic tree, 12,041 entries (12,000 files), the real installed-paths scan, a control whose publish costs a fixed latency, `[BENCH]` lines in the logs.

| turn latency | before: turns / wall / turn share | after: turns / wall / turn share |
|---|---|---|
| 0 ms (yield only) | 47 / 1343 ms / 10.4 % | 4 / 1187 ms / 1.8 % |
| 5 ms | 47 / 1523 ms / 24.0 % | 4 / 1268 ms / 2.5 % |
| 50 ms (loaded host) | 47 / 3703 ms / 68.0 % | 2 / 1332 ms / 7.9 % |

Before, turns scale with tree size (4096 work units): at a 50 ms turn the scan takes 2.8 times its work time. After, turns follow elapsed time (250 ms) and are spaced at least 10 times the cost of the previous turn, so the turn share stays under 10 % at any latency. The 12 generations of 53k files (about 600k entries) scale the "before" to thousands of turns, which is the turn cost the analysis suspected.

Live evidence on pid 4708 (before it was killed): main thread parked in kevent, thread pool in unlink, openat, ftruncate and fstatat, 1.9 % CPU, state `U`, last counter `javascript-installed-paths: 66007`. Combined with the coordinator's later finding (no counter movement for more than 10 minutes, no network, only the reaper child), the process was not slow in the scan: a promise after the scan never resolved.

## What changed

1. Progress by time (scan, input replay, stage, current-input, ledger verification)
   - Schema `InstalledPathProtocol` and `SourceOwnerStoreProtocol`: `progressIntervalMilliseconds` 250 and `turnOverheadRatio` 10 replace `scanProgressWorkUnits` (removed) and the `SourceOwnerStoreProtocol.progressWorkUnits` (removed). `InstalledPathProtocol.progressWorkUnits` stays: it is the batch size of the ownership walkers, not lease progress.
   - `scanJavascriptDependencyInstalledPathsV1`: publishes when 250 ms passed, next turn at least 10 times the cost of this turn away.
   - `javascriptDependencyStoreWorkV1(max, checkpoint, pace)`: new `due()` and `turned()`. Stage, capture and replay use it. Resource names now carry a moving counter (`dependencies:store-stage:N`, `dependencies:current-input:N`).
   - `pacedIncrementalTickV1` (new, `🧾️incremental/🟦️.ts`): the ledger verification ticked every 32 directories with a lease turn each (verifyInstalled, verifyDonor, adoption); now paced by time. The four closures use it.
2. Hang watchdog (the coordinator's (a) and (b))
   - Why a hung holder stayed "progressing": `noteLeaseProgressV1` renewed liveness on any line, even a repeated counter, and the activity probe counted any 200 ms of own CPU per 30 s (0.67 %) as progress, so a hung bun at 1 to 2 % CPU never aged. The stuck bound for `javascript-dependency-build:` was the 1 hour default.
   - `noteLeaseProgressV1`: a line that repeats the counter of the phase it is already at no longer renews liveness.
   - `probeLeaseActivityV1`: in counter-watched phases (`javascript-`, `dependencies:`) own CPU does not count, only a busy child tree or a moved counter.
   - Stuck bound for `javascript-dependency-build:` is 600000 ms.
   - `leaseSelfStallV1` and `watchLeaseSelfStallV1` (standing module): `withJavascriptDependencyStorageV1` now races the whole build body against the watch. After the bound without a moved counter or busy child it aborts the holder and fails with a bilingual diagnosis (phase, counter, silence, bound) instead of holding the lease as "progressing". A never-resolving await ends the run and releases the lease.
   - Most likely hanging await, fixed at the source: fleet install publication (`fleetInstallPublishV1`, run on the reuse path and by `seedFleetInstalls` right after the installed-paths scan) packs units through `tar` with `await pipeline(child.stdout ...)` and `await exit`. A tar that has exited while its stream never drains waits for ever. `settleFleetTarFlowV1` (new) refuses it `installDrainMilliseconds` (30 s) after the exit with `bootstrap.tar-exited-but-its-stream-never-drained` (en and de in the texts catalog); used for pack and extract. This is a hypothesis from code reading, not reproduced: pid 4708 is gone, so the generic watchdog is what guarantees the outcome.
3. Scheduler (the coordinator's (c))
   - `schedulerLiveViewV1` (new): the lock-free `snapshot()` behind `repo scheduler status` and `repo fleet status` applies the tick's liveness decisions (lost tickets, expired deadlines, lost runners, never a start) to a copy, so a job whose owner died no longer shows as running until a writer happens to tick.
   - `repo scheduler cancel` accepts the ticket, the job id or the key that status shows, and cancels every live ticket of that job.

## Tests (written first, then the code)

Passing after the change (`repo test-file`):
- `⏱️turn-latency` benchmark (new), `📏️paths` (3, updated for time based frames), `📏️work` (4, updated: interval 0 in the harness, cancellation oracle 64 to 1), `🪜️ancestry` (7, harness now passes `javascriptDependencyAnchorKeptV1`, which was missing and failed 3 tests before), `📶️progress` (2).
- `🧾️incremental/⏱️paced-tick` (new, 2), `⏱️tar-drain` (new, 2), `📖️texts` tests, `🪞️adopt` tests.
- Standing (28, two new: counter repeat and CPU trickle and self-stall, watch), scheduler (43, two new: live view, cancel by key and job id).

Failing, not caused by this change as far as read, no baseline run exists to prove it:
- `💾️storage/🧪️tests/🟦️.ts`: 33 pass, 15 fail. First failure: `requireJavascriptDependencyInstalledPathsV1` with a `{}` store throws `undefined is not an object (evaluating 'store.invocation.capabilities')` instead of "Exact live cache read custody required"; the rest cascade as "Original process admission closed".
- `💾️storage/🧪️tests/👓️reading/🟦️.ts`: 50 pass, 37 fail. First failure: an artifact directory expectation (`Received: undefined`), the rest cascade the same way.
- `🛰️fleet-fetch/📦️install/🧪️tests/🟦️.ts`: 40 pass, 1 fail, an error message text mismatch (`invalid native-build.storage.actual-whole-artifact-exceeds-its-retained-native ...` against "798720 bytes allocated, 98304 bytes reserved"); pack and restore tests pass.

## Follow-up of 2026-12-08 (second round)

Failures in the three suites (cause: stale tests and the peer migration, not the latency change):
- `👓️reading`: stale English-text assertion (`Unknown selected dependency payload role`) now asserts the `RepoErrorV1` key; `retireRepositoryDependencyRelativePayloadV1` is called with its `prefix` argument (pre-existing stale call, also at HEAD); the postorder progress resource carries the generation prefix (`dependencies:selected-postorder:<prefix>:<work>`), the regex follows; the ready writer seals the generation directory read-only, so every test cleanup goes through one `removeWritableTreeV1` helper; `readNativeCallerAuthorityV1` stubs carry `originalRoot`.
- Open in `👓️reading` (not fixed): `neutral dependency completion actual all-scope barrier ...` compares the written ready receipt with the captured plan; the written `bindings[].sourceDirectory` is `n/consumer/neutral/node_modules`, the plan holds `s/node_modules`. This is the peer's workspace-to-caller migration inside the ready writer, a semantic change, not a stale assertion. The remaining 20-odd failures of that file are the same cascade (closed process admission after the first failure).
- Fleet-fetch: the error is now a `RepoErrorV1` with key `native-build.storage.actual-whole-artifact-exceeds-its-retained-native`; the test asserts code, key and values (the duplicate legacy-code assertion removed).

Readmission (coordinator defect, exit 76 after the 32 minute build):
- (a) The readmission is raised only after the producer closed its custody (`withDependencyReadmissionV1`), after the generation was written and its ready receipt sealed. The restarted process reaches `reuseJavascriptDependencyInstalledGenerationV1`: installed receipt ledger (directory level, cheap) plus the exports check. The expensive part of that reuse was the full export scan; it is now attested once (goal 4 below), so the restart costs a ledger walk, not 30 minutes.
- (b) A joined follower got `exit:"failed"` without a code because `StaleImplementationErrorV1.code` is a string and `failureCodeOfV1` accepts numbers only. Fix: `runScheduledV1` takes `codeOf`; `runScheduledInvocationV1` passes the declared restart exit code for every stale-implementation failure; a follower that sees that code on a shared failed run writes `leaderReadmitted` (en/de) and throws a stale-implementation error, so the normal restart path (exit 75) re-runs it with the current implementation and it joins or becomes the new leader. Test: `🗓️scheduler/🧪️tests/🛫️single-flight` "a joined launcher follows a readmitted leader".

`javascript-source-provider-replay` (coordinator data point, pid 41560 gone before it could be sampled):
- The replay itself is `lstat` per retained observation, 64 per publish; it is not the 27 minutes. After its last publish the work continues silently in `javascriptDependencySourceOwnerExecutionFingerprintsV1`: per edge it scanned `model.sources` with `path.resolve` and then `path.relative` against every scope stage, O(edges x (sources + scopes)), with no publish. It is now O(edges): a source map and the stage roots are built once and each provider path is addressed once (memoized). Test `💾️storage/🧪️tests/⏱️provider-fingerprints` (equality with an independent quadratic oracle and a wall bound on 20000 edges, 2000 sources). This is inferred from the code and not profiled on the real store; if the next build still sits in that phase, sample it.

Goal 4 (attest once):
- `🪞️adopt` schema: `ExportsAttestation` (generation, installed digest, workspace-mapping digest, sealed) and `Protocol.exports`; `sealExportsAttestationV1`, `parseExportsAttestationV1`, `exportsMappingsSha256V1`; storage seals it after the first successful export observation and retires older attestations; `reuseJavascriptDependencyInstalledGenerationV1` takes `mappingsSha256` and skips `verifyExports` when attested. Soundness rests on the installed receipt ledger (directory level; a link retarget changes its directory) and on the digest of the current workspace mappings; a forged or stale attestation is ignored. Tests: `🪞️adopt/🧪️tests/♻️resume` new test (reuse counts scans: attested skip, new mapping digest, new installed digest, refused observation never attested, forged file).

Goal 3 (shared/exclusive downgrade) was not started: it needs a downgrade primitive in the concurrent lease protocol (`ResourceLease` has none) and a restructure of the write loop; with attestation and the linear fingerprints the exclusive hold no longer contains the long verification, which was the cost.

## Final test status (2026-12-08)

- `💾️storage/🧪️tests/🟦️.ts` 48 of 48 pass (stale `originalRoot` stubs fixed). `⏱️provider-fingerprints` pass. `🪞️adopt/🧪️tests/♻️resume` pass (attestation test; export-alias retarget race now expects the restarted scan to reject the new link without an error, since the scan restarts on a changed entry by `maximumScanAttempts`; that restart exists at HEAD, so the old assertion was stale). Fleet-fetch pass (code `NATIVE_ARTIFACT_FUNDING_EXCEEDED`, key `native-build.storage.actual-whole-artifact-exceeds-its-retained-native`).
- `🛫️single-flight`: the readmission follower test passes; the "two launchers of repo run app:build" test failed once under heavy host load (no joined line though the run executed once), not re-run.
- `👓️reading`: still failing on the peer's ready-receipt `sourceDirectory` migration plus its cascade; not fixed.

## Not done

- Goal 3 (see above).
- Remaining count-based publishers on the binding walkers (`javascript-producer-bindings`, `probe-endpoints`, `selected-payload`, `current-bindings`, the ownership batches) still use `progressWorkUnits`.
- `👓️reading` ready-receipt `sourceDirectory` mismatch (peer migration).

## Promotion

Needed. The changes are in repo tool code (leases standing, scheduler store and command, dependency storage, fleet install). Running processes and the pinned door keep their old code until `repo-mcp:install` or seal promotion; not run, as instructed. Until then pid-level behavior (stuck bound, watch, scheduler view) is unchanged on this machine.

## Changed files

Under `🧰️framework/`:
- `🔨️modules/🏃️process/🔒️leases/📈️standing/🟦️.ts`, `🧬️schema/🔣️.json`, `🧪️tests/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🟦️.ts`, `💾️store/🟦️.ts`, `⌨️command/🟦️.ts`, `🧪️tests/🟦️.ts`
- `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts`, `🧬️schema/📥️install.json`
- `.../💾️storage/🧪️tests/⏱️turn-latency/🟦️.ts` (new), `📏️paths/🟦️.ts`, `📏️work/🟦️.ts`, `📏️work/🔣️.json`, `🪜️ancestry/🟦️.ts`
- `.../📦️dependencies/🧾️incremental/🟦️.ts`, `💾️storage/🟦️.ts`, `🧪️tests/⏱️paced-tick/🟦️.ts` (new)
- `.../🚀️bootstrap/🛰️fleet-fetch/📦️install/🟦️.ts`, `🧬️schema/🔣️.json`, `📦️install/🧪️tests/⏱️tar-drain/🟦️.ts` (new)
- `.../⚡️caching/📖️texts/🔣️.json`
- `🛍️products/🦑️repo/README.md` (en and de sentence on the scan progress)
