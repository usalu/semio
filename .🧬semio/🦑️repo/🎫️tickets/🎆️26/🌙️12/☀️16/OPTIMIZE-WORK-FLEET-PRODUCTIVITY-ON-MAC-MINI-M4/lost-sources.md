# Lost sources behind the missing imports (2026-12-20)

Scanner: `import-export-scan.ts`. Before 113 faults (83 names, 29 files, 1 deliberate fixture `gone`), after 94 (see end). Journals: 881 MB, all origins; blobs: 131 499 scanned (10 h) plus an orphan scan (blobs no journal references) and the g1-m03 harvest.

## Root causes (by names, 83)
| # | Cause | Names | Evidence |
| --- | --- | --- | --- |
| 1 | Test published, source put never reached the journal (authoring worker retired/probation, paused or replaced leftovers); g1-m04 later re-put the tests blind (`base null`, 12-20 06:48-13:46) so they look fresh | 51 | no retained journal version of the source and no blob in the store contains the name; orphan scan only finds pre-12-14 blobs |
| 2 | g1-m01 mass publish 2026-12-16 23:18:25-23:21 (1017 puts in 3 min, 901 with a base) that replaced the fleet head of its paths with an older tree (e.g. cas volume 18 372 -> 3 408 B, budget 29 215 -> 9 229 B); only partly undone by m12/m15/m20 | 11 names (+10 more among restored/conflict rows) | `origins/g1-m01/segments`, compare `m01all` below |
| 3 | Overwrite ping-pong between machines on one file within seconds (m03/m07/m12/m14/m20/server, 12-15 16:41, 12-16 17:30, 12-17 01:22-02:27 and 10:16-10:42, 12-18 04:56 hostsSummary by m14 `base null`) | 11 | per-name rows |
| 4 | Deliberate removal (12-17): m12 five edits 01:53-01:58 of disk-watermark, m03 deletes of image-slack 01:39, overlay volume module deleted (commit a4148354808 12-17 21:11) | 7 | tests of the old behaviour stay |
| 5 | Fixed by other agents during this session | 2 | rescan |

The m01 burst reached far beyond exports: scratchpad `m01all.json` lists 449 paths whose current content still differs from a 3-way merge that undoes m01 (145 clean, 304 with conflicts); JSON policies, schemas and python oracles are among them, which is why restored code still fails on missing policy keys (`reclaimProfiles`, reserve 3 % vs 8 %). Bulk reverting was not done: it needs per-file owner judgement.

## One row per missing name
| Name | Directory | Verdict | Cause | Action / evidence | Rescan |
| --- | --- | --- | --- | --- | --- |
| DiskImageFactsV1 | 🧹️disk-watermark | deliberately removed, tests stale (open) | m12 12-17 01:55 edit chain; overlay volume module deleted (commit 12-17 21:11); restoring made 15+ tests fail on policy drift; restore reverted | tests importing it need owner decision; blob 4322a7b7 | rescan: still missing |
| HostServiceClockV1 | ⛓️hold-and-wait | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| HostsSummaryRecordV1 | 📇️summary | restored | ping-pong/overwrite: 12-18 04:56 g1-m14 base None | 3-way merge of lost blob 29109552 into current file | rescan: resolved |
| NativeFundedRetirementCompletionV1 | 🔌️operations | fixed by another agent | - | present in tree at rescan (m14 17:02 / m03 17:07) | rescan: resolved |
| OWNED_JOINED_SERVE_NONCE_ENV_V1 | 🧾️serve-receipt | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| SnapshotVitestSourcesV1 | 📋️used | restored (new code) | tests-first, source lost/never landed | type added from the only consumer shape (testFileVitestSourcesV1); used tests 10 pass | rescan: resolved |
| StorageGrowPortV1 | 💾️storage-gate | restored | m01 burst 12-16 23:19-23:21 | 3-way merge of lost blob b2944bf2 into current file | rescan: resolved |
| admissionAloneV1 | 🎟️admission | restored | ping-pong/overwrite: 12-16 17:30 g1-m12 base c48f4c | 3-way merge of lost blob 9cf45acb into current file | rescan: resolved |
| admitsNativeImageDiskRecoveryV1 | ⌨️cli | lost, restorable, merge conflicts (open) | m01 burst 12-16 23:19 | blob 833ce753 ; hand merge with current needed | rescan: still missing |
| cacheHostAreaIdsV1 | 🧾️ledger | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| cacheImageRetirementModeV1 | 🛌️idle | restored | ping-pong/overwrite: 12-18 21:12 g1-server base c51852 | 3-way merge of lost blob fb956241 into current file | rescan: resolved |
| cacheSelectedImagesV1 | ⌨️command | restored | ping-pong/overwrite: 12-17 02:27 g1-m14 base 26d5d8 | 3-way merge of lost blob 26d5d817 into current file | rescan: resolved |
| cargoOffloadAllowedV1 | 🦀️cargo-grant | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| casHostBoundV1 | 🌡️partition | restored | m01 burst 12-16 23:19-23:21 | 3-way merge of lost blob b51e6db0 into current file | rescan: resolved |
| casOwnedVolumePartitionV1 | 🌡️partition | restored | m01 burst 12-16 23:19-23:21 | 3-way merge of lost blob b51e6db0 into current file | rescan: resolved |
| casVolumeRunV1 | 🧊️volume | restored | m01 burst 12-16 23:19-23:21 | 3-way merge of lost blob 815b7ed0 into current file | rescan: resolved |
| dashboardCatalogEnvironmentV1 | 📦️installation | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| decideDiskImagesV1 | 🧹️disk-watermark | deliberately removed, tests stale (open) | m12 12-17 01:55 edit chain; overlay volume module deleted (commit 12-17 21:11); restoring made 15+ tests fail on policy drift; restore reverted | tests importing it need owner decision; blob 4322a7b7 | rescan: still missing |
| detachNestedNativeImagesV1 | 📈️grow | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| discountSparseGrowthV1 | 💽️disk | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| diskCompactFutileUntilV1 | 🎛️controller | lost, restorable, merge conflicts (open) | m01 burst 12-16 23:19 | blob 06722ff8 ; hand merge with current needed | rescan: still missing |
| diskCompactSameEvidenceV1 | 🎛️controller | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| diskFloorLookaheadBytesV1 | 🧹️disk-watermark | deliberately removed, tests stale (open) | m12 12-17 01:55 edit chain; overlay volume module deleted (commit 12-17 21:11); restoring made 15+ tests fail on policy drift; restore reverted | tests importing it need owner decision; blob 4322a7b7 | rescan: still missing |
| diskImageFirstV1 | 🧹️disk-watermark | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| diskImageGrowthRateV1 | 🧹️disk-watermark | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| diskImageReclaimV1 | 🧹️disk-watermark | deliberately removed, tests stale (open) | m12 12-17 01:55 edit chain; overlay volume module deleted (commit 12-17 21:11); restoring made 15+ tests fail on policy drift; restore reverted | tests importing it need owner decision; blob 4322a7b7 | rescan: still missing |
| diskInodeAdmissionV1 | 🧹️disk-watermark | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| diskVolumeScaledBytesV1 | 🧹️disk-watermark | deliberately removed, tests stale (open) | m12 12-17 01:55 edit chain; overlay volume module deleted (commit 12-17 21:11); restoring made 15+ tests fail on policy drift; restore reverted | tests importing it need owner decision; blob 4322a7b7 | rescan: still missing |
| fundedHostPlanV1 | 📏️decision | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| generatedStageV1 | 🧱️stages | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| guardedCacheUnlinkV1 | 🏃️runner | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| hostServiceBlockedV1 | ⛓️hold-and-wait | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| hostServiceClockV1 | ⛓️hold-and-wait | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| hostServiceHeldExceededV1 | ⛓️hold-and-wait | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| hostServiceHoldV1 | ⛓️hold-and-wait | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| hostsSummaryLineV1 | 📇️summary | restored | ping-pong/overwrite: 12-18 04:56 g1-m14 base None | 3-way merge of lost blob 29109552 into current file | rescan: resolved |
| hostsSummaryV1 | 📇️summary | restored | ping-pong/overwrite: 12-18 04:56 g1-m14 base None | 3-way merge of lost blob 29109552 into current file | rescan: resolved |
| imageSlackDueV1 | 🖼️image-slack | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| laneBirthRequirementV1 | 📍️placement | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| laneDemandBytesV1 | 🧵️lane | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| laneHostFreeDeficitBytesV1 | 📍️placement | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| laneImageHostKeepBytesV1 | 🧩️image | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| laneLearnedBytesV1 | 🏊️pool | lost, restorable, merge conflicts (open) | m01 burst 12-16 23:19 | blob 6dfd7a63 ; hand merge with current needed | rescan: still missing |
| laneOwnsImageV1 | 🧵️lane | restored | ping-pong/overwrite: 12-17 12:13 g1-server base 0102d8 | 3-way merge of lost blob 0102d836 into current file | rescan: resolved |
| mandatoryShrinkTargetV1 | 📏️decision | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| nativeBuildFailureEvidenceV1 | 🩺️failure-diagnosis | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| nativeBuildSetMarkerV1 | 🧩️component-pass | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| nativeImageNestedDevicesV1 | 📈️grow | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| nativeUndeclaredHolderV1 | 🏃️runner | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| ownedJoinedServeReceiptPluginV1 | 🧾️serve-receipt | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| ownedNativeImageRunnerV1 | 🎛️command | lost, restorable, merge conflicts (open) | ping-pong 12-17 10:42 g1-m07 base 43ffad | blob 43ffad05 ; hand merge with current needed | rescan: still missing |
| planPoolDiskAdmissionV1 | 🏊️pool | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| playgroundRetainedEntriesMatchV1 | 🔤️entries | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| poolLaneFootprintBytesV1 | 🏊️pool | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| poolLaneReservedBytesV1 | 🏊️pool | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| processExistsV1 | 🌊️relay | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| processZombieV1 | 🌊️relay | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| queueBlockingIndexV1 | ⚖️fairness | restored | ping-pong/overwrite: 12-15 16:41 g1-m03 base 64ebc2 | 3-way merge of lost blob 64ebc222 into current file | rescan: resolved |
| readCacheSupersedeManifestV1 | 🧾️ledger | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| readElasticGrowArgumentsV1 | ♻️reset | restored | m01 burst 12-16 23:19-23:21 | 3-way merge of lost blob a76b4829 into current file | rescan: resolved |
| readGeneratedStageResultV1 | 🧱️stages | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| readImageReclaimReceiptV1 | 🔌️real | deliberately removed, tests stale (open) | m12 12-17 01:55 edit chain; overlay volume module deleted (commit 12-17 21:11); restoring made 15+ tests fail on policy drift; restore reverted | tests importing it need owner decision; blob 33a7591b | rescan: still missing |
| readOwnedJoinedServeReceiptV1 | 🧾️serve-receipt | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| readReadyWorkersAsyncV1 | 🩺️workers | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| releaseDependencyAdvisoryRequestV1 | 🏃️run | restored (new code) | tests-first, source lost/never landed | taken from g1-m03 harvest blob 39e13cfa (unpublished edit, additive); dependency-capacity test 20 pass | rescan: resolved |
| removeTreeResilientV1 | 📏️tree | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| reportWasmFailureV1 | 🕸️wasm-build | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| repositoryPartitionDrainMillisecondsV1 | 📦️budget | restored (new code) | m01 burst | added rotation+drain functions to budget/🟦️.ts from blob 9ac81c2f adapted to current elastic layout; drain test 7 pass | rescan: resolved |
| requireLaneFitV1 | 🏊️pool | lost, restorable, merge conflicts (open) | m01 burst 12-16 23:19 | blob 6dfd7a63 ; hand merge with current needed | rescan: still missing |
| resolveDiskImageMarksV1 | 🧹️disk-watermark | deliberately removed, tests stale (open) | m12 12-17 01:55 edit chain; overlay volume module deleted (commit 12-17 21:11); restoring made 15+ tests fail on policy drift; restore reverted | tests importing it need owner decision; blob 4322a7b7 | rescan: still missing |
| retainedCompilerFileCountV1 | 📥️snapshot | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| retireInputOwnersV1 | 🤲️continuations | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| retryRetainedArtifactV1 | 💽️recovery | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| retryWasmCargoOnTempfailV1 | 🕸️wasm-build | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| scheduledTaskFailureLinesV1 | 🗓️schedule | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| snapshotBindDependenciesV1 | 📌️read | restored | m01 burst 12-16 23:19-23:21 | 3-way merge of lost blob 48c03e08 into current file | rescan: resolved |
| staleDaemonDecisionV1 | 🔄️stale-daemon | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| wardenAdoptionDispositionV1 | 🔁️loop | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| withNativeBuildStartupPhaseV1 | 🧩️component-pass | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| withRepositoryCompilerLeaseScopeV1 | 📥️opening | lost, restorable, merge conflicts (open) | ping-pong 12-17 12:32 g1-server base 94b158 | blob 94b15864 ; hand merge with current needed | rescan: still missing |
| withoutHostRequesterV1 | 🌡️host-capacity | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |
| workerStatusProvisioningPhaseV1 | 🚦️activation | fixed by another agent | - | present in tree at rescan (m14 17:02 / m03 17:07) | rescan: resolved |
| writeNativeBuildSetMarkerV1 | 🧩️component-pass | never landed in store (open) | source put never journaled; test put by retired/probation or paused worker; no blob in store (131k blobs scanned) or harvest | list; implementation not unambiguous | rescan: still missing |

Test results of the restored groups (bun test, one file at a time): drain 7 pass; snapshot used 10 pass; dependency-capacity 20 pass; summary 4 pass; lane owns-image 2 pass; fairness blocker 1 pass; host-bound-cap 3 pass; bound-generation 4 pass; retirement-mode 1 pass; cas owned-volume 2 pass 4 fail and allocated 0 pass 4 fail (import fixed, policy reserve 3 % in vectors vs 8 % in policy json: drift, not import); admission alone 1 pass 2 fail (growth tolerance policy drift). Tests blocked by a new missing export `windowsFileTimeUnixMillisecondsV1` in `agent-sessions/ancestry/native` (in flight by another agent, not in the original list): cas idle/command, cli grow, cache-gc rust-scope.

## Open files (MISSING-FILE, rescan)
- `/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🧪️tests/🏃️runner/🟦️.ts` -> `./🔣️.json`
- `epo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🧪️tests/🔁️churn/🟦️.ts` -> `./member-identity.json`
- `s/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/⌨️cli/🧪️tests/🦀️dependency-recovery/🟦️.ts` -> `./🐍️python.json`
- `ducts/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect/🧪️tests/👯️fsmonitor-daemons/🟦️.ts` -> `../../../../../../🤝️shared-worktree/🌿️git/🧯️daemons/🟦️.ts`
- `/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🌱️sibling-seed/🧪️tests/🟦️.ts` -> `./🔣️budget.json`
- `work/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/📌️plan-pin/🧪️tests/🟦️.ts` -> `./🔣️hold.json`
- `️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🧠️admission-memo/🧪️tests/🟦️.ts` -> `./🔣️lookup.json`
- `roducts/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🚪️admission/🧪️tests/🐘️heavy-ahead/🟦️.ts` -> `./🔣️.json`
- `rk/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧪️tests/🛡️snapshot-guard/🟦️.ts` -> `./namespace.json`
- `🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/📦️artifacts/sealed-receive.test.ts` -> `./sealed-receive.json`
- `modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🔒️read-session/🧪️tests/🟦️.ts` -> `./budget.json`
- `products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🐍️uv/🧪️tests/🟦️.ts` -> `./🎟️claim-lifecycle.json`
- `epo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/🕸️units/🟦️.ts` -> `./lane-live.json`
- `epo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/🕸️units/🟦️.ts` -> `./lane-live.schema.json`

Fixtures of the same kind (`./...json` next to a test authored by a worker whose put of the fixture was dropped) fall under cause 1.

## Not done and why
- Joined serve receipt (`readOwnedJoinedServeReceiptV1`, `ownedJoinedServeReceiptPluginV1`, `OWNED_JOINED_SERVE_NONCE_ENV_V1`): schema `🔣️joined.json` and test exist, but the proof derivation in the fixture (`f6df...`) could not be reproduced (HMAC variants tried), so it is not unambiguous. `successor/joined` still cannot load. Needs the m13 tree or the author.
- disk-watermark image/floor names and image-slack receipt: restoring made the file depend on the deleted overlay module and policy keys; reverted to the current file. Decide: delete the stale tests (image-areas, growth-rate, volume, inode-admission, slack-due, reclaim) or reintroduce the feature.
- Conflicting merges kept in scratchpad `mg/` (cli recovery plan, lane pool, controller, native image runner, opening).
- blob 545165512d56 (type b) is not re-examined.

## Follow-up (coordinator round 2)
- Blocked tests rerun after `windowsFileTimeUnixMillisecondsV1` landed: cache-gc rust-scope 1 pass 0 fail; cas idle 0 pass 2 fail and cas command 1 pass 1 fail (`hdiutil create` fails in this environment: disk-image creation, not code); cli grow, cache-gc runner and native-undeclared still fail on missing exports (`retireRepositoryProductLaneIfQuiescentV1`, `guardedCacheUnlinkV1`, `nativeUndeclaredHolderV1`).
- Unpublished edits (`~/.local/share/semio/unpublished-edits-2026-12-20`: m03 232, m10 31, m17 22, m21 30 files): only two hits, both already landed (`releaseDependencyAdvisoryRequestV1` blob 39e13cfa04a7 and `workerStatusProvisioningPhaseV1` blob e365ecafbdbb, origin g1-m03). None of the other 51 never-landed names is in any of the four harvests; more workers may follow.
- Hand merges: lane pool passed (fit test 2 pass 0 fail, imports fine) but its removal is the m01 burst, so it was undone per the no-m01-restore rule; blob 6dfd7a63, merge in scratchpad `mg/d4552ec0.merged`. Opening undone (lease-admission 0 pass 6 fail after the merge, current file is newer in all five conflicts). Not attempted because the focused test cannot pass: cli (grow test blocked by another missing export), controller (needs `diskCompactSameEvidenceV1`, never landed), native-image runner (its test file `runner/🟦️.ts` is itself missing a fixture).
- Nothing from the g1-m01 burst was restored and no policy value changed; the 449 paths are in `m01-burst.md`.

## Stale image tests left as they are (for the user)
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🧪️tests/📏️volume/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🖼️image-slack/🧪️tests/♻️reclaim/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🖼️image-slack/🧪️tests/🧽️slack-due/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/🎯️image-areas/🟦️.test.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/🎯️image-areas/🪜️escalation.test.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/📈️growth-rate/🟦️.ts`

## Restores made before the m01 rule arrived (disclosure)
These files were changed before the instruction not to restore m01 burst content; the pre-merge bytes are in scratchpad `mg/<tag>.cur` and can be put back on request: cas partition (8d8cc442), cas volume (d7c15c75), storage-gate (9c5484c5), reset script (7b0bfc37), budget drain functions (added by hand, not a merge), cacheSelectedImages command (5b584d31, ping-pong not m01), others in the table marked restored with cause "m01 burst".
