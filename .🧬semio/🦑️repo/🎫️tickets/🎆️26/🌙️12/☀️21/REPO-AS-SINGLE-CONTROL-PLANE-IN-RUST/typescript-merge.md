# TypeScript side of the replica overwrite / TypeScript-Teil der Replik-Überschreibung (2026-12-22)

## EN

### Merged or restored

Paths are below `🧰️framework/`. Every file has a copy under `🗑️generated/merge-after/` (bytes before the first edit under `merge-before/`).

1. **Remote execution**: `🌐️remote-execution/🟦️.ts` (FLEET_QUEUE / FLEET_ROSTER) and `🏃️execution/🧬️schema/🌐️remote-execution.json` (additive; Rust embeds it), `🚀️offload/🚦️admission`, `🚀️offload/🟦️.ts` (2 conflicts), `🚛️beyond-host` (3 conflicts) and its test (three newer cases got `cause:"host-limit"`).
2. **Host capacity**: `🛡️warden/🟦️.ts` (3 conflicts; the strict `hostWardenStateFreshV1` body kept, as the state-skew test and `warden-freshness.json` require), `🎫️gate/🟦️.ts` (clean).
3. **Native dependencies**: `🏗️native/🟦️.ts` (clean; adds `nativePythonDependencyProjectV1`).
4. **14:06 wave**:
   - kept copy restored: resident start `🔣️.json`, `identity-collection.json`, `retained-check.test.ts`, `retained-check.json`, mcp build-surface test, agent lease, scheduler test, remote-cache sealed, containment test, worker-status `🟨️status.mjs`, mcp release test, tempfail, lane, why-not-ready cases;
   - three-way merged: host-capacity windows test, worker, placement, mcp release `🟦️.ts`, unit-cache `📜️script.ts`, admission (plus the `inspectSchedulerReceiptExecutablesV1` import), scheduler, why-not-ready (`🟦️.ts`, test, `🔣️.json`), semio tools backend, store-receipt.
   - the `🚢️status` test restore was tried and reverted: its demand tests expect a contract the later live source replaced;
   - `🏃️process/🟦️.ts` and `📋️native-orchestration/🟦️.ts`: only the frozen release source parameter was merged back (release `🟦️.ts` passes it and the live functions ignored it). Live's later argument design (`--release`, JSON diagnostics) stays, and `retained-check.test.ts` was adapted to it;
   - kept live: every other row, where live has newer exports or named types, or already contains the kept content.
5. **Schema and fixture pairs** (coordinator's point; checked against what present code reads):
   - `🚀️offload/🧬️schema`: `deadline.wasmLinkedFloorMilliseconds` added to the closed definition. **Rust embeds this file; additive.**
   - `🛰️remote-operation/🧬️schema`: added `limits.maximumProgressLineCharacters` (value 4096, chosen by me; present code sliced with `undefined`) and the definition `ProgressFixture`. Additive.
   - Eligibility fixture: the newer `eligibility.test.ts` had lost its scan cases to the older HEAD fixture of the same name. Both sets are kept now (`cases` old, `scans` new), and `eligibility.test.ts` reads `scans`.
6. `🔧️tools/🐙️semio/🧬️schema`: `then`/`else` of `CacheSettlement` declare `source`, which strict ajv requires. Same meaning; test 55/0.
7. `🧺️fleet-collect/🧪️tests/👯️fsmonitor-daemons`: import path had one `../` too many.

Task 5 names: `jumps`, `payloadsV1` and `sourceClosureLoaderV1` are exported in the present tree. `hostsSummaryV1` and `contentRunsV1` have tests but no implementation in the tree or in `.cache/f/lost`; not invented.

### Load check

248 non-test modules (everything I changed plus native-build admission, remote-execution, build ⌨️command) imported one by one with the pinned bun. All load except worker threads, test-only modules and two entry scripts that exit by design.

### Tests

| Test (below 🧰️framework) | Result | Runner |
|---|---|---|
| warden-admission / warden state-skew / gate status | 1/0, 4/0, 2/0 | repo test-file |
| server fleet-queue / offload fleet-queue / beyond-host | 1/0, 1/0, 16/0 | repo test-file |
| dependencies python routing | pass | repo test-file |
| offload / scheduler / why-not-ready | 47/0, 45/0, 12/0 | bun |
| worker / store-receipt / semio tools / sealed remote cache | 21/0, 20/0, 55/0, 11/0 | bun |
| lane busy / containment / windows capacity / resident start | 7/0, 16/0, 7/0, 3/0 | bun |
| eligibility.test.ts / help-runtime | all pass, 2/0 | bun |
| pressure-checkpoint ownership, v2-contract / signed cache / authored-progress | 6/0, 2/0, 2/0, 2/0 | bun |
| retained-check (cargo module) / release-source-lane / plan-handoff / demand yield / mcp identity | 2/0, 1/0, 1/0, 5/0, 1/0 | bun |
| admission 🟦️.ts | 15/6: needs a parent `repo` script invocation; under repo test-file it did not finish | bun |
| admission alone | 1/2: two admission laws fail; my merge did not touch these functions | bun |
| retained-check.test.ts | 2/1: expects a caller whose original mode is not release to be refused; live forces release instead. Owner's decision | bun |
| retained-plan-inspect | 1/4: expects the previous `inspectFrozenRepoReleasePlanV1`; my merge changed it to the store pass-through that `plan-handoff.test.ts` and `inspectHeldRepositoryCargoReleaseV1` implement. The two tests contradict each other | bun |
| mcp release 🟦️.ts | 8/1: workspace-lock settlement fails in the checkout-snapshot module | bun |
| 🚢️status (HEAD version) | 1/0 | bun |
| mcp build-surface test | runs no test under bun (0/0): unverified | bun |

### Open and not fixed

- `📦️release/🧪️tests/production-preflight.test.ts` 2/1: the test (12-20, untracked) still expects `cataloguePreflight.maximumBytes` and `catalogueRuntimeTextV1`; the source uses the checkout extent and `catalogueRuntimeFromTextV1`.
- `eligibility/🧪️tests/🟦️.test.ts`: 3 failures; expects `examinedEntries` / `"protected"`, which the source does not have.
- `🔐️write-denied`: 0/2; `writeDeniedMemoMilliseconds` is implemented nowhere (not in HEAD, not in lost copies).
- `🛰️remote-operation` test: 1 failure; the policy expects `dev process-matrix` to be remote, the catalogue (embedded in Rust) does not mark it.
- `IDLE_ADMISSION_POLICY_V1.reasons` does not exist in any version of the schema; `imageReclaimReasonTextV1` would throw, and nothing calls it.
- Nested `repo` commands inside `repo test-file` fail with "pinned partition holds no kernel"; the same files were run directly with bun.
- `repo test-file` also ended with exit 75 (no usable sealed door group while the tree is edited, and memory admission).
- Tests of the remote-execution suite need the pinned `bazel`, not provisioned here: `SEMIO_TOOL_BAZEL=/usr/bin/false` was set, so anything that needs bazel fails instead of running. No download was made.

### Unverified

- No cargo build; Rust side of the additive schema changes unbuilt.
- "Kept live" rows are decided from content and imports, not all by a test.

### Unresolved imports

- `🏃️process/🏗️build/🌡️host-capacity/⛓️hold-and-wait/🟦️.ts` lacks `HostServiceClockV1`, `hostServiceBlockedV1`, `hostServiceClockV1`, `hostServiceHeldExceededV1`, `hostServiceHoldV1` (imported by `🏃️process/🏗️build/🌡️host-capacity/🧪️tests/⏲️service-held/🟦️.ts`)
- `🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts` lacks `fundedHostPlanV1`, `mandatoryShrinkTargetV1` (imported by `🏃️process/🏗️build/🌡️host-capacity/🧪️tests/💰️funded-plan/🟦️.ts`)
- `🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts` lacks `wardenAdoptionDispositionV1` (imported by `🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🛡️grant-covers-life/🟦️.ts`)
- `🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts` lacks `cargoOffloadAllowedV1` (imported by `🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🚀️offloadable/🟦️.ts`)
- `🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️host/🧮️commitment/🚧️refusal.ts` lacks `describeHostCommitmentHoldersV1` (imported by `📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🧪️tests/holder-wait.test.ts`)
- `🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📈️grow/🟦️.ts` lacks `detachNestedNativeImagesV1`, `nativeImageNestedDevicesV1` (imported by `🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📈️grow/🧪️tests/🪆️nested/🟦️.test.ts`)
- `🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🟦️.ts` lacks `ownedNativeImageRunnerV1` (imported by `🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🧪️tests/🏃️runner/🟦️.ts`)
- `🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🪦️funded-retirement/🟦️.ts` lacks `classifyPersistentFundedRetirementContinuationV1` (imported by `🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🪦️funded-retirement/continuation.test.ts`, `🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🪦️funded-retirement/🟦️.test.ts`)
- `🏃️process/📦️artifacts/🏗️native-build/📈️telemetry/🟦️.ts` lacks `createTimelineAppenderV1` (imported by `🏃️process/📦️artifacts/🏗️native-build/📈️telemetry/🧪️tests/timeline-budget.test.ts`)
- `🏃️process/📦️artifacts/🏗️native-build/📥️inputs/🤲️continuations/🟦️.ts` lacks `retireInputOwnersV1` (imported by `🏃️process/📦️artifacts/🏗️native-build/📥️inputs/🤲️continuations/🧪️tests/🔚️retirement/retirement.test.ts`)
- `🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/📏️lines/🟦️.ts` lacks `clearCargoSourceLinesV1`, `recordCargoSourceLinesV1`, `stageCargoSourceLinesV1` (imported by `🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/📏️lines/🧪️tests/🟨️.mjs`)
- `🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/📣️diagnostic.ts` lacks `withNativeBuildStartupPhaseV1` (imported by `🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧪️tests/🔎️startup.test.ts`)
- `🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts` lacks `nativeBuildSetMarkerV1`, `writeNativeBuildSetMarkerV1` (imported by `🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧪️tests/🪢️set-marker/🟦️.test.ts`)
- `🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🩺️failure-diagnosis/🟦️.ts` lacks `nativeBuildFailureEvidenceV1` (imported by `🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🩺️failure-diagnosis/🧪️tests/aggregate-evidence.test.ts`)
- `🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/📦️retention/📥️snapshot/🟦️.ts` lacks `retainedCompilerFileCountV1` (imported by `🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/📦️retention/🧪️tests/🧮️file-count/file-count.test.ts`)
- `🏃️process/📦️artifacts/🕸️wasm-build/🟦️.ts` lacks `reportWasmFailureV1`, `retryWasmCargoOnTempfailV1` (imported by `🏃️process/📦️artifacts/🕸️wasm-build/🧪️tests/tempfail-retry.test.ts`, `🏃️process/📦️artifacts/🕸️wasm-build/🧪️tests/🩺️failure/🟦️.ts`)
- `🏃️process/🔒️leases/⚖️fairness/🟦️.ts` lacks `queueBlockingIndexV1` (imported by `🏃️process/🔒️leases/⚖️fairness/🧪️tests/🚦️blocker/🟦️.ts`)
- `📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/📜️script.ts` lacks `readElasticGrowArgumentsV1` (imported by `📚️library/🏗️build/🚀️bootstrap/⌨️cli/🧪️tests/💽️image-recovery/grow.test.ts`)
- `📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts` lacks `withRepositoryCompilerLeaseScopeV1` (imported by `📚️library/⚡️caching/📦️artifacts/💾️storage/🧪️tests/lease-admission.test.ts`)
- `📚️library/⚡️caching/💾️storage/🧾️ledger/🟦️.ts` lacks `cacheHostAreaIdsV1`, `readCacheSupersedeManifestV1` (imported by `🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧪️tests/🪢️set-marker/🟦️.test.ts`, `📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/🏠️host-areas/🟦️.test.ts`, `📚️library/🏗️build/🧹️cache-gc/🧪️tests/🪢️superseded/🟦️.ts`)
- `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/📍️placement/🟦️.ts` lacks `laneBirthRequirementV1`, `laneHostFreeDeficitBytesV1` (imported by `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🆘️host-free/🧪️tests/🟦️.ts`, `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/📍️placement/🧪️tests/birth-reclaim.test.ts`)
- `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts` lacks `laneLearnedBytesV1`, `planPoolDiskAdmissionV1`, `poolLaneFootprintBytesV1`, `poolLaneReservedBytesV1`, `requireLaneFitV1` (imported by `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/💾️disk-admission/🟦️.ts`, `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/🧮️fit/🟦️.ts`)
- `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts` lacks `laneImageHostKeepBytesV1` (imported by `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🆘️host-free/🧪️tests/🟦️.ts`)
- `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts` lacks `laneDemandBytesV1`, `laneOwnsImageV1` (imported by `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/💾️disk-admission/🟦️.ts`, `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🧪️tests/owns-image.test.ts`)
- `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/📏️tree/🟦️.ts` lacks `removeTreeResilientV1` (imported by `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/📏️tree/🧪️tests/🔁️resilient-removal/🟦️.ts`)
- `📚️library/🎛️commands/🛠️dev/🎮️playground/🤝️successor/🟦️.ts` lacks `withRetainedJoinedBrowserSessionV1` (imported by `📚️library/🎛️commands/🛠️dev/🌱️birth/🎭️matrix-renderer/📡️transport/🚪️entry.ts`)
- `📚️library/🎛️commands/🛠️dev/🎮️playground/🧱️stages/🟦️.ts` lacks `generatedStageV1`, `readGeneratedStageResultV1` (imported by `📚️library/🎛️commands/🛠️dev/🎮️playground/🧱️stages/🧪️tests/🟦️.ts`)
- `📚️library/🎛️commands/🛠️dev/📡️scan-feed/🌐️all/🟦️.ts` lacks `isAllGeneratedStageV1` (imported by `📚️library/🎛️commands/🛠️dev/🎮️playground/🧱️stages/🧪️tests/generated-routing.test.ts`)
- `📚️library/🎛️commands/🛠️dev/📸️cut/🔤️entries/🟦️.ts` lacks `playgroundRetainedEntriesMatchV1` (imported by `📚️library/🎛️commands/🛠️dev/📸️cut/🧪️tests/🔤️closure.test.ts`)
- `📚️library/🏗️build/🌡️host-capacity/⌨️command/🌊️relay/🟦️.ts` lacks `processExistsV1`, `processZombieV1` (imported by `📚️library/🏗️build/🌡️host-capacity/🧪️tests/🏁️lingering-run/🟦️.ts`)
- `📚️library/🏗️build/🌡️host-capacity/💽️disk/🟦️.ts` lacks `discountSparseGrowthV1` (imported by `📚️library/🏗️build/🌡️host-capacity/💽️disk/🧪️tests/🛟️sparse-discount/🟦️.ts`)
- `📚️library/🏗️build/🌡️host-capacity/🟦️.ts` lacks `withoutHostRequesterV1` (imported by `📚️library/🏗️build/🏡️resident/🧪️tests/👻️requester-gone/🟦️.ts`)
- `📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🎛️controller/🟦️.ts` lacks `diskCompactFutileUntilV1`, `diskCompactSameEvidenceV1` (imported by `📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/💽️compact-backoff.test.ts`)
- `📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts` lacks `DiskImageFactsV1`, `decideDiskImagesV1`, `diskFloorLookaheadBytesV1`, `diskFloorSparseImagesV1`, `diskImageFirstV1`, `diskImageGrowthRateV1`, `diskImageReclaimV1`, `diskInodeAdmissionV1`, `diskVolumeScaledBytesV1`, `resolveDiskImageMarksV1` (imported by `🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🧪️tests/📏️volume/🟦️.ts`, `📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/🎯️image-areas/🟦️.test.ts`, `📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/🎯️image-areas/🪜️escalation.test.ts`, `📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/📈️growth-rate/🟦️.ts`, `📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/📥️inode-admission.test.ts`, `📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/🛟️floor/🟦️.ts`)
- `📚️library/🏗️build/🏛️sealed/🟦️.ts` lacks `publicationPhasedV1` (imported by `📚️library/🏗️build/🏛️sealed/🔁️promoter/🎟️capacity/🧪️tests/current-admission.test.ts`)
- `📚️library/🏗️build/🏛️sealed/🧪️tests/🔗️import-closure/🧫️fixtures/📁️some/lib.ts` lacks `gone` (imported by `📚️library/🏗️build/🏛️sealed/🧪️tests/🔗️import-closure/🧫️fixtures/📁️some/main.ts`)
- `📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/🟨️.mjs` lacks `HOST_SEAL_ENVIRONMENT_V1`, `directSnapshotPinEnvironmentV1`, `hostSealOfEnvironmentV1` (imported by `📚️library/🏗️build/🏡️resident/🧪️tests/🌐️host/direct-pin.test.ts`, `📚️library/🏗️build/🏡️resident/🧪️tests/🔏️host-seal/🟦️.ts`, `📚️library/🏗️build/🏡️resident/🧪️tests/🔏️host-seal/🧪️vectors.test.ts`)
- `📚️library/🏗️build/🏡️resident/🏛️service/🌐️host/🟨️.mjs` lacks `reapStalePredecessorV1` (imported by `📚️library/🏗️build/🏡️resident/🟨️.d.mts`)
- `📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🟨️.mjs` lacks `ToolRunV1` (imported by `📚️library/🏗️build/🏡️resident/🔐️consent/🏠️host/🟨️.d.mts`)
- `📚️library/🏗️build/🏡️resident/🚪️client/🛰️plan/🟨️.mjs` lacks `bootPhaseLabelV1` (imported by `📚️library/🏗️build/🏡️resident/🧪️tests/🏷️stall-phase/🟦️.ts`)
- `📚️library/🏗️build/📸️snapshot/📌️read/🟦️.ts` lacks `snapshotBindDependenciesV1` (imported by `📚️library/🏗️build/📸️snapshot/📌️read/🔗️bound-generation/🧪️tests/🟦️.ts`)
- `📚️library/🏗️build/🕸️graph/📥️inference/🔎️owner-discovery/🏭️farm/🟨️.mjs` lacks `ownerWalkFarmBindingV1` (imported by `📚️library/🏗️build/🕸️graph/🧮️derived-nodes/🧩️closure-kinds/🏭️walk-farm/🧪️tests/🟦️.ts`)
- `📚️library/🏗️build/🗄️cas/🌡️partition/🟦️.ts` lacks `casHostBoundV1`, `casOwnedVolumePartitionV1` (imported by `📚️library/🏗️build/🗄️cas/🧪️tests/🏝️allocated/🟦️.ts`, `📚️library/🏗️build/🗄️cas/🧪️tests/🧊️owned-volume/🟦️.ts`, `📚️library/🏗️build/🗄️cas/🧪️tests/🪢️host-bound-cap/🟦️.test.ts`)
- `📚️library/🏗️build/🚀️bootstrap/⌨️cli/🟦️.ts` lacks `admitsNativeImageDiskRecoveryV1` (imported by `📚️library/🏗️build/🚀️bootstrap/⌨️cli/🧪️tests/💽️image-recovery/grow.test.ts`)
- `📚️library/🏗️build/🚢️fleet-status/🖥️hosts/📇️summary/🟦️.ts` lacks `HostsSummaryRecordV1`, `hostsSummaryLineV1`, `hostsSummaryV1` (imported by `📚️library/🏗️build/🚢️fleet-status/🖥️hosts/🧪️tests/📇️summary.test.ts`)
- `📚️library/🏗️build/🧭️invocation/🗓️schedule/🟦️.ts` lacks `scheduledTaskFailureLinesV1` (imported by `📚️library/🏗️build/🧭️invocation/🗓️schedule/🧪️tests/mcp-lock-diagnostic.test.ts`)
- `📚️library/🏗️build/🧹️cache-gc/⌨️command/🟦️.ts` lacks `cacheSelectedImagesV1` (imported by `📚️library/🏗️build/🧹️cache-gc/🧪️tests/rust-scope.test.ts`)
- `📚️library/🏗️build/🧹️cache-gc/🏃️runner/🟦️.ts` lacks `guardedCacheUnlinkV1`, `nativeUndeclaredHolderV1` (imported by `📚️library/🏗️build/🧹️cache-gc/🏃️runner/🧪️tests/🟦️.test.ts`, `📚️library/🏗️build/🧹️cache-gc/🧪️tests/native-undeclared.test.ts`)
- `📚️library/🏗️build/🧹️cache-gc/🛌️idle/🟦️.ts` lacks `cacheImageRetirementModeV1` (imported by `📚️library/🏗️build/🧹️cache-gc/🛌️idle/🧪️tests/🛌️retirement-mode.ts`)
- `📚️library/🏗️build/🧺️fleet-collect/🔄️stale-daemon/🟦️.ts` lacks `staleDaemonDecisionV1` (imported by `📚️library/🏗️build/🧺️fleet-collect/🧪️tests/🔄️stale-daemon.test.ts`)
- `📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🟦️.ts` lacks `preparedWorkspaceLockInputsV1` (imported by `📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧪️tests/🔐️workspace-lock/🟦️.ts`)
- `🤝️shared-worktree/🔁️replica/🕳️blind-journal/🟦️.ts` lacks `contentRunsV1` (imported by `🤝️shared-worktree/🔁️replica/🕳️blind-journal/🧪️tests/🟦️.test.ts`)
- `🤝️shared-worktree/🖼️fixed-images/🟨️.mjs` lacks `attachCasVolumeV1` (imported by `🤝️shared-worktree/🖼️fixed-images/🧪️tests/🟦️.ts`)
- `🧑‍💻dev/🔌️vite-plugins/🧾️serve-receipt/🟦️.ts` lacks `OWNED_JOINED_SERVE_NONCE_ENV_V1`, `ownedJoinedServeReceiptPluginV1`, `readOwnedJoinedServeReceiptV1` (imported by `📚️library/🎛️commands/🛠️dev/🎮️playground/🤝️successor/🔗️joined/🟦️.ts`, `📚️library/🎛️commands/🛠️dev/🎮️playground/🤝️successor/🔗️joined/🧪️tests/🔬️.test.ts`)

Imports of files that do not exist / Importe nicht vorhandener Dateien:

- `📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/🕸️units/🟦️.ts` → `./lane-live.json`
- `📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/🕸️units/🟦️.ts` → `./lane-live.schema.json`
- `📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🔒️read-session/🧪️tests/🟦️.ts` → `./budget.json`
- `📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🐍️uv/🧪️tests/🟦️.ts` → `./🎟️claim-lifecycle.json`
- `📚️library/🏗️build/🕸️graph/📥️load/🌱️sibling-seed/🧪️tests/🟦️.ts` → `./🔣️budget.json`
- `📚️library/🏗️build/🕸️graph/📥️load/📌️plan-pin/🧪️tests/🟦️.ts` → `./🔣️hold.json`
- `📚️library/🏗️build/🕸️graph/📥️load/🧠️admission-memo/🧪️tests/🟦️.ts` → `./🔣️lookup.json`
- `📚️library/🏗️build/🕸️graph/🚪️admission/🧪️tests/🐘️heavy-ahead/🟦️.ts` → `./🔣️.json`
- `📚️library/🏗️build/🚀️bootstrap/⌨️cli/🧪️tests/🦀️dependency-recovery/🟦️.ts` → `./🐍️python.json`
- `📚️library/🏗️build/🧹️cache-gc/🧪️tests/🛡️snapshot-guard/🟦️.ts` → `./namespace.json`
- `📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🧪️tests/🔁️churn/🟦️.ts` → `./member-identity.json`
- `🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🧪️tests/🏃️runner/🟦️.ts` → `./🔣️.json`

## DE

Zusammengeführt wurden Remote Execution samt Offload, Host-Kapazität (Warden, Gate), die nativen Abhängigkeiten und der TypeScript-Teil der 14:06-Welle, jeweils mit den Schemas, Texten und Testdaten, die der Code liest. Alle geänderten Module laden mit bun (außer Worker-Threads, reinen Testmodulen und zwei Einstiegsskripten, die planmäßig enden). Ergänzt wurden in zwei Schemas fehlende Einträge (nur additiv; das Offload-Schema bettet auch Rust ein). Offen: veraltete Tests (production-preflight, eligibility `🟦️.test.ts`), die nirgends umgesetzte Merkfunktion für verweigerte Schreibzugriffe (write-denied), die Katalogzeile `dev process-matrix`, `hostsSummaryV1` und `contentRunsV1` ohne Implementierung sowie die unten aufgeführten ungelösten Importe. Die Tabellen und Listen oben gelten für beide Sprachen. Ungeprüft: kein Cargo-Build.
