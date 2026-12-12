# GTF: graph test suites green again (12/11)

All reds were fixture/fake drift against the current real API, mostly red at HEAD already (not caused by GMI's owner split, whose code is untouched). One real code bug found and fixed (duplicate export).

## Done
- Extracted-load harnesses (stale-facts, repair-rounds, seal-under-churn world): `loadBuildGraphAttemptV1` grew many collaborators (checkpoint, journal, partial segments, sibling seed, recycle, headroom, `useWorkspaceAnalysisStoreV1` through the dynamic import). New shared `tests/graph/load-stubs` (`inertLoadPortsV1`) holds the inert ports; each harness spreads it first and overrides only what it observes. Also added to the fakes: `discoverOwnerOrderedV1` (real function) on the producer, `sourceAnalysisCountersV1`/`shareObservationRowsV1` on the observation fake, workspace-store module in `importModuleV1`; repair-rounds: `registryAskV1` returns the registry digest, recycle state expects `limitMegabytes` (new carried field).
- source-demand (11 fails): `readBuildSourceInputMatchesV1` no longer returns `compileMatched` (test derives it from `compileByTarget`); fragment ports `authored`, `owner`, `profileMarkV1`; target-policy exports `targetWorkClassV1/targetExclusionsV1/excludedInputConflictV1` (extracted list + assembly stubs); `projectSourcePathV1` port for inputs/assembly; revision test supplies `implementationAuthorityFilesV1`/`ignoredSectionsV1` (now roster imports); `selectIgnoredOutputContractsV1` port for generated-output closures; fixture `requiredNamespaces` follows the wgpu browser-build contract (`ajv`, `typescript`, same as the sibling boot-cache fixture).
- owner-names: mock `projectWithDefaults` returns `targets:{}`.
- heavy-child: order dependence, the native-owner test left a live child in the root's heavy farm, so the later "child spawned/booked" tests got the reused child (0 spawns). The native test now closes the farm.
- REAL CODE BUG: `⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts` exported `requireNxAuthorizerEntrySitesDeclaredV1` twice (computed entry sites and worker roles); esbuild refused the file ("Multiple exports"). Renamed the worker-role check `requireNxAuthorizerWorkerRolesDispatchedV1`, entry-sites test follows, and `🏛️sealed/🔁️promoter` now calls both checks (previously only one could run).

## Verified by running (`repo test-file`)
stale-facts 3/3, repair-rounds 35/35, seal-under-churn 5/5, source-demand 34/34, owner-names 1/1, authorizers entry-sites 3/3 and entry-closure 3/3. heavy-child 6/6 (was 4 pass, 2 fail).

## Not done
- Promoter/authorizer change is not run end-to-end (sealed promotion); only its unit tests.
