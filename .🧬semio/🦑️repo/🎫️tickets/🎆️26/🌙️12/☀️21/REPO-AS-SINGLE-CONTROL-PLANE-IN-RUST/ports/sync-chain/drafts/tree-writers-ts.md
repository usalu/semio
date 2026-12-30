# Writers into the shared tree (TypeScript engine and .mjs side processes)

State: the tree of `drafts/set-safety-ts.patch`; line numbers are of that state. Scope: the shared-worktree module; inline test files left out. The primitive itself (`🔁️replica/🧱️replace/🟦️.ts`) is not listed.

Matching lines: 39 in functions that go through the primitive, 51 harmless (read), 20 open, 909 in functions that write outside the shared tree (classified by what the file works on, NOT read line by line). A function counted as primitive may also hold harmless writes (temporaries, mkdir).

## Open in `set-safety-ts.patch`, closed by `healer-requests-ts.patch`

After that patch both healers only write a request under `.cache/f/requests/tree/`; the daemon carries it out (`🔁️replica/🧾️requests/🟦️.ts` `carry`, through the primitive).


- `🔁️replica/🧷️sidecars/🚑️healer/🩹️held-release/🟨️.mjs` `audit` (:194, :195, :196, :199, :200, :204, :213, :214, :214, :214) open: looks at the file, then renames the stage over it; a write in between is lost. Plain .mjs that cannot import the TypeScript primitive: needs a .mjs twin or has to call a repo verb
- `🔁️replica/🧷️sidecars/🚑️healer/🩹️held-release/↩️restore/🟨️.mjs` `audit` (:167, :168, :169, :172, :173, :177, :191, :192, :192, :192) open: same as held-release

## Through the primitive

- `🔁️replica/🟦️.ts` `respell` (:347) primitive: case-only rename of the file the register means
- `🔁️replica/🟦️.ts` `holdOverDeleteV1` (:2349) primitive: delete of a held path (was: look, unlink)
- `🔁️replica/🟦️.ts` `mergeActOnV1` (:2494, :2495, :2495, :2502) primitive: clean merge of a stale put (was: look, rename over)
- `🔁️replica/🟦️.ts` `staleLeftover` (:2519) primitive: delete of a stale leftover (was: copy to lost, unlink)
- `🔁️replica/🟦️.ts` `rebaselineDiscardV1` (:2541) primitive: delete at a rebaseline (was: copy to lost, unlink)
- `🔁️replica/🟦️.ts` `retire` (:3245) primitive: delete of a file that lost a structural clash (was: copy to lost, unlink)
- `🔁️replica/🛬️materialise/🟦️.ts` `restoreTornV1` (:48, :50, :53, :54) primitive: torn file restore
- `🔁️replica/🛬️materialise/🟦️.ts` `replaceTarget` (:90, :95) primitive: the one door of the apply path
- `🔁️replica/🛬️materialise/🟦️.ts` `resolveConflictV1` (:324, :324, :325, :326) primitive: keep-local resolution (was: copyFile over the target)
- `🔁️replica/🚧️quarantine/🟦️.ts` `putJudgedV1` (:23, :25) primitive: the helper of both
- `🔁️replica/🚧️quarantine/🟦️.ts` `quarantineStalePutsV1` (:90, :90, :93, :94, :98, :99, :100) primitive: restore of stale content (was: look, rename over; staged beside the target)
- `🔁️replica/🚧️quarantine/🟦️.ts` `reassertHeadPathsV1` (:131, :131, :132, :134, :135, :136) primitive: rewrite of the head content (was: look, rename over; staged beside the target)
- `🔁️replica/🧳️change-sets/🚦️gate/🟦️.ts` `hold` (:155, :176, :176, :176) primitive: change set, all or nothing
- `🔁️replica/🧲️adopt/🟦️.ts` `setAside` (:490) primitive: set-aside at adoption (was: copy to lost, unlink)

## Harmless (read)

- `🖼️fixed-images/🟨️.mjs` `ensureFixedImageMarkersV1` (:27, :27, :32) harmless: exclusive create of empty markers
- `🚧️boundary/🟦️.ts` `sweepLitterV1` (:299) harmless: removes only the names the boundary policy calls litter
- `🔁️replica/🟦️.ts` `showPendingV1` (:301, :302, :302) harmless: writes only .cache/f/publish-pending.json
- `🔁️replica/🟦️.ts` `linksWork` (:362, :362, :364) harmless: creates and removes its own random probe name
- `🔁️replica/🟦️.ts` `keepUnexplainedV1` (:1242, :1243) harmless: copies out of the tree into lost/
- `🔁️replica/🟦️.ts` `settleDeletions` (:3164) harmless: chmod only; no content changes
- `🔁️replica/🟦️.ts` `eventProbe` (:4676) harmless: writes only .git/semio-canary; .git is not shared
- `🔁️replica/↩️undo/🟦️.ts` `placeFile` (:42, :42, :43, :44, :45, :45, :47, :48, :49, :50) harmless: installs on a free name only (link, else exclusive copy; was: a rename fallback); staged under .cache/f/tmp (was: beside the target)
- `🔁️replica/↩️undo/🟦️.ts` `restoreEntries` (:68, :69) harmless: mkdir and exclusive symlink
- `🔁️replica/🥾️entry/🟨️.mjs` `hydrateWorktreeV1` (:1376, :1378, :1379, :1379, :1379, :1379) harmless: installs on a free name only (link, else exclusive write); staged under .cache/f/tmp (was: rename over, staged beside)
- `🔁️replica/🛬️materialise/🟦️.ts` `sweepDisplaced` (:83, :84) harmless: removes only displaced names of the old Windows path; no product caller left
- `🔁️replica/🛬️materialise/🟦️.ts` `removeEmptyTreeV1` (:461) harmless: rmdir only
- `🔁️replica/🛬️materialise/🟦️.ts` `materialiseWork` (:505, :515, :531, :556, :570, :576) harmless: rmdir of an empty directory, removal of empty directory trees from the leaves up (was: recursive rm, which removed a file put there meanwhile), chmod; files and links go through replaceTarget
- `🔁️replica/🥾️bootstrap/🟦️.ts` `normaliseNamesV1` (:307) harmless: rename to the NFC name only when no sibling has it; runs before join, no daemon
- `🔁️replica/🥾️bootstrap/🟦️.ts` `settleBootstrapV1` (:335, :336, :337, :338, :340, :341, :343, :343, :344) harmless: moves the file into lost/, then installs on the free name only (was: rename over)

## Outside the shared tree (by role of the file)

- `🌿️git/🟦️.ts` — .git, git probes in their own names, .cache/f: `works`, `pinDirectory`, `git`, `volumeV1`, `gitVersionV1`, `probeSymlinks`, `probeCase`, `clearInfoExcludeV1`, `discardStaleMultiPackIndex`, `sweepGitGarbageV1`, `repairGitConfigV1`, `repairGitShallowV1`, `ask`
- `🌿️git/🧯️daemons/🟦️.ts` — .git, git probes in their own names, .cache/f: `recordHelperRetirementV1`
- `🔐️access/🟦️.ts` — access records outside the shared tree: `writeAccessV1`, `clearAccessV1`
- `🗺️topology/🧭️addresses/🟦️.ts` — machine configuration and service files outside the tree: `sweepFleetTemporariesV1`, `writeAtomic`, `currentHostname`
- `🗺️topology/⌨️command/🟦️.ts` — machine configuration and service files outside the tree: `interactiveRunV1`, `runNativeReplicaV1`, `spawnProbe`, `fleetHttpProbeV1`
- `🗺️topology/🥾️provision/🟦️.ts` — machine configuration and service files outside the tree: `publishKitV1`, `pruneKitLitterV1`
- `🗺️topology/🛠️service/🟦️.ts` — machine configuration and service files outside the tree: `realServiceDefinitionPortsV1`
- `📒️journal/🟦️.ts` — the store: `reclaimStagingV1`, `renameWithRetry`, `make`, `replaceFile`, `cloneFile`, `copyHashedV1`, `copyVerifiedV1`, `touchBlobV1`, `storeBlobV1`, `repairBlobV1`, `publishFlatHeadV1`, `quarantineCorruptLineV1`, `writeSnapshotV1`
- `📒️journal/🧹️staging-trees/🟦️.ts` — the store: `createStagingTreeV1`, `reclaimStagingTreesV1`
- `🎣️tiers/🟦️.ts` — .cache/f: `ensureHintsV1`, `readHintsV1`, `writeHintV1`
- `🖼️fixed-images/🟨️.mjs` — fixed-image directories: `run`, `system`, `quarantineFixedImageMarkersV1`
- `🖼️fixed-images/🛡️detach/🟨️.mjs` — fixed-image directories: `realPathV1`
- `🚧️boundary/🔤️fold/📜️script.ts` — .cache/f reports: `renderFoldTableV1`
- `🚧️boundary/🔤️normalize/📜️script.ts` — .cache/f reports: `next`
- `🔏️file-mode/🟦️.ts` — mode bits of a file the caller names: `chmodFileOnlyV1`
- `🗜️compaction/🟦️.ts` — the store: `retireSegmentsV1`, `pruneSnapshotsV1`, `restoreTrash`, `settle`, `withCompactionLockV1`, `writeCompactionRecordV1`, `remove`
- `🗜️compaction/🧲️lag-snapshot/🟦️.ts` — the store: `writeAtomic`, `claimLagSnapshotV1`, `pruneLagRecordsV1`
- `🛡️resilience/🟦️.ts` — code snapshots, health and logs in the store, the machine directory and .cache/f: `runSelfCheckV1`, `pruneCodeSnapshotsV1`, `sealCodeV1`, `pruneLostV1`, `rotateLogV1`, `writeHealthV1`, `writeRefusedPathsV1`, `writeRunHistoryV1`, `pinEventVersionV1`, `publishCodeSnapshotV1`, `pruneStoreCodeV1`, `installBootStageV1`
- `🔁️replica/📜️script.ts` — .cache/f, the store or the machine directory: `main`
- `🔁️replica/🟦️.ts` — .cache/f, the store or the machine directory: `logStaleWriteV1`, `caseIgnored`, `normalisationIgnored`, `setSyncEnabledV1`, `syncPath`, `writeJson`, `takeSteal`, `acquireLock`, `noteRestartHandled`, `takeVerifyRequestV1`, `answerVerifyV1`, `askDaemonVerifyV1`, `post`, `requestRepairV1`, `writeDriftRecordV1`, `repairV1`, `openReplicaV1`, `checkpointReplicaV1`, `settleRecoveryV1`, `ensureHome`, `freshBlob`, `markRebaselineAtV1`, `rebaselineLiftV1`, `watchUnpublishedV1`, `audit`, `auditHeld`, `drainReleases`, `armProgressExit`, `keepEntry`
- `🔁️replica/🪃️take-back/🟦️.ts` — gate state under .cache/f: `writeAtomic`, `takeBackGateV1`
- `🔁️replica/🧯️delete-breaker/🟦️.ts` — store and .cache/f ledgers: `writeDeleteConfirmV1`, `takeDeleteConfirmV1`
- `🔁️replica/🧯️delete-breaker/🗑️ledger/🟦️.ts` — store and .cache/f ledgers: `writeAtomic`, `pruneDeleteBatchesV1`, `appendDeleteDecisionV1`
- `🔁️replica/🧯️delete-breaker/🔗️replica/🟦️.ts` — store and .cache/f ledgers: `quarantineIncomingV1`, `settleQuarantineV1`
- `🔁️replica/💾️state/🟦️.ts` — .cache/f, the store or the machine directory: `writeCheckpointV1`, `appendWalV1`
- `🔁️replica/🗃️lost-layout/🟦️.ts` — lost/: `syncedV1`, `secureCopyV1`, `lostKeepV1`
- `🔁️replica/🅿️park/🟦️.ts` — .cache/f, the store or the machine directory: `parkV1`, `unparkV1`
- `🔁️replica/⚓️durable/🟦️.ts` — .cache/f, the store or the machine directory: `createDurabilityV1`
- `🔁️replica/🥾️entry/🟦️.ts` — boot entry: machine directory, sealed code and native binaries under .cache: `lastLine`, `admitEntryScriptV1`, `migrateAgentV1`
- `🔁️replica/🥾️entry/🟨️.mjs` — boot entry: machine directory, sealed code and native binaries under .cache: `writeAtomic`, `settleDeadRecoveryV1`, `bootChannelV1`, `sealGateV1`, `sweepRefreshCandidatesV1`, `gateVersion`, `dryImportV1`, `keepLastGoodV1`, `pruneRunsV1`, `clearReplicaTmpV1`, `pruneSnapshots`, `blockedEvidenceV1`, `sampled`, `write`, `launch`, `selfCheckRecordV1`, `stageNativeV1`, `withdrawNativeV1`, `promoteNativeV1`, `sealed`, `publishNativeV1`, `gateNativeV1`, `stepped`, `attachFixedImagesInBackgroundV1`, `freeDiskInBackgroundV1`, `selfTestV1`, `metadata`
- `🔁️replica/🛬️materialise/🟦️.ts` — .cache/f, the store or the machine directory: `heldAncestorV1`, `installMerged`, `install`, `writeLostManifestV1`, `prune`, `current`
- `🔁️replica/🏮️status/🟦️.ts` — .cache/f, the store or the machine directory: `writeReplicaStatusV1`
- `🔁️replica/🧷️sidecars/🟦️.ts` — machine and store state: `writeAtomicV1`, `signalSidecarTreeV1`, `logFile`, `revoke`, `begin`
- `🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs` — machine directory, mesh state, store, build outputs and caches: `meshManagedDirectoryReadV1`, `writeAtomic`, `keygen`, `meshEnsureKeysV1`, `meshDefaultRouteMacV1`, `run`, `meshInstallServiceV1`, `meshEnsureToolV1`, `meshHardenWindowsV1`, `meshProvisionV1`, `strip`, `attempt`, `meshSyncOnV1`, `meshSyncOffV1`, `meshStatusPartsV1`, `meshMountsV1`, `meshPathKindV1`, `meshPathFlagsV1`, `meshPathOpenV1`, `meshRebaselineV1`, `meshAdoptLeaseV1`, `meshAdoptV1`, `meshDiskStatusV1`, `meshImagePortsV1`, `say`, `meshCollectLedgerV1`, `meshRemoveV1`, `meshRemoveImageRemnantsV1`, `meshRemoveUnrecoverableImagesV1`, `meshHealDependencyLinkV1`, `heal`, `appendLine`, `meshWriteTranscriptV1`, `boundLog`, `start`
- `🔁️replica/🧷️sidecars/🕸️mesh/🩺️service/🟨️.mjs` — machine directory, mesh state, store, build outputs and caches: `spawn`
- `🔁️replica/🧷️sidecars/🕸️mesh/🔭️census/🟨️.mjs` — machine directory, mesh state, store, build outputs and caches: `censusBasesV1`, `censusPortsV1`, `censusSpawnV1`
- `🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🟨️.mjs` — machine directory, mesh state, store, build outputs and caches: `run`, `mounts`
- `🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🧽️reclaim/🟨️.mjs` — machine directory, mesh state, store, build outputs and caches: `reclaimPortsV1`
- `🔁️replica/🧷️sidecars/🕸️mesh/🧹️build-outputs/🟨️.mjs` — machine directory, mesh state, store, build outputs and caches: `run`, `buildOutputsGitIgnoredV1`, `buildOutputsGitTrackedV1`, `buildOutputsHoldersV1`, `buildOutputsPortsV1`
- `🔁️replica/🧷️sidecars/🕸️mesh/🧩️gate-closure/🟨️.mjs` — machine directory, mesh state, store, build outputs and caches: `installGateClosureV1`
- `🔁️replica/🧷️sidecars/🕸️mesh/🧺️lost/🟨️.mjs` — machine directory, mesh state, store, build outputs and caches: `(top)`
- `🔁️replica/🧷️sidecars/🕸️mesh/🛡️detach/🟨️.mjs` — machine directory, mesh state, store, build outputs and caches: `realPathV1`
- `🔁️replica/🧷️sidecars/🚑️healer/🟨️.mjs` — store and machine state: `writeAtomic`, `healAcquireLeaseV1`, `healAuditFileV1`, `healReleaseLeaseV1`, `healAuditV1`, `origin`
- `🔁️replica/🧷️sidecars/🚑️healer/🪞️heads/🟨️.mjs` — store and machine state: `skip`
- `🔁️replica/🧷️sidecars/🚑️healer/🔁️loop/🟨️.mjs` — store and machine state: `healLoopWriteV1`
- `🔁️replica/🧷️sidecars/🚑️healer/🧹️disk-sweep/🟨️.mjs` — store and machine state: `diskSweepListV1`, `headOf`
- `🔁️replica/🧷️sidecars/🚑️healer/🩹️held-release/🟨️.mjs` — store and machine state: `heldReleaseIgnoredV1`
- `🔁️replica/🧮️operations/🟦️.ts` — store maintenance and temporary dry-run copies: `seedV1`, `remove`, `previewRepairOfV1`, `dryOpenReplicaV1`, `smokeBootV1`
- `🔁️replica/📣️conflicts/🟦️.ts` — .cache/f conflict logs: `replaceLocal`, `retrieveConflictV1`, `loadStrict`, `mismatch`
- `🔁️replica/📣️conflicts/🔒️holds/🟦️.ts` — .cache/f conflict logs: `appendConflictEventV1`, `queueResolutionV1`, `takeResolutionsV1`
- `🔁️replica/⌨️command/🟦️.ts` — .cache/f, the store or the machine directory: `sets`
- `🔁️replica/🔬️profile/🟦️.ts` — .cache/f, the store or the machine directory: `profileOnceV1`
- `🔁️replica/✂️live-cut/🟦️.ts` — .cache/f, the store or the machine directory: `readNativeReplicaCutV1`, `writeReplicaCutV1`
- `🔁️replica/📍️relocate/🟦️.ts` — machine and image state: `writeJson`, `carry`, `carryImagesV1`, `record`
- `🔁️replica/📥️staged-put/🟦️.ts` — .cache/f, the store or the machine directory: `drop`
- `🔁️replica/🔠️case-guard/🟦️.ts` — .cache/f, the store or the machine directory: `renameCaseV1`
- `🔁️replica/🧩️converge/🟦️.ts` — .cache/f, the store or the machine directory: `writeConvergeV1`
- `🔁️replica/🛰️relay/🟦️.ts` — store relay: `replaceText`, `relayBlob`, `newest`, `relayOnceV1`, `noFlat`
- `🔁️replica/🥾️bootstrap/🟦️.ts` — .cache/f, the store or the machine directory: `retireSupersededV1`, `recordBootstrapV1`, `writeBootstrapArchiveV1`, `guard`, `size`
- `🔁️replica/🆕️newer-code/🟦️.ts` — .cache/f code snapshots: `write`, `writeNewerCodeRecordV1`, `nothing`
- `🔁️replica/🚧️quarantine/🟦️.ts` — .cache/f, the store or the machine directory: `stagingV1`, `gitHeadHashV1`, `releaseHeldPutsV1`
- `🔁️replica/🧳️change-sets/🚦️gate/🟦️.ts` — .cache/f, the store or the machine directory: `stagedOf`
- `🔁️replica/🧲️adopt/🟦️.ts` — .cache/f, the store or the machine directory: `runGit`, `writeMarker`, `adoptV1`
- `🔁️replica/🚒️edit-health/🔌️adapters/🟦️.ts` — .cache/f, the store or the machine directory: `runEditHealthGrantV1`, `live`
- `🔁️replica/🔓️index-lock/🟦️.ts` — .cache/f, the store or the machine directory: `run`, `sightOf`
- `🔁️replica/📶️protocol/🟦️.ts` — .cache/f, the store or the machine directory: `advertiseProtocolV1`
- `🔁️replica/🏛️authority/🟨️.mjs` — .cache/f request queue: `writeAuthorityBatchV1`, `takeAuthorityRequestsV1`
- `🔁️replica/🛟️supervisor/🟦️.ts` — boot directory and code snapshots: `writeAtomic`, `readProcessStartV1`, `publishDirected`, `install`, `blockedEvidenceV1`, `sampled`, `run`, `write`, `candidateOnce`, `supervise`
- `🔁️replica/🛟️supervisor/🩺️ready-watchdog/🟦️.ts` — boot directory and code snapshots: `writeReadyRestartsV1`
- `🔁️replica/🛟️supervisor/🐕️activity-watchdog/🟦️.ts` — boot directory and code snapshots: `writeActivityRestartsV1`
- `🔁️replica/🧯️dry-import/🟦️.ts` — .cache/f, the store or the machine directory: `dryImportRefusalV1`
- `🔁️replica/🐕️apply-stall/🟦️.ts` — .cache/f, the store or the machine directory: `writeApplyStallV1`
- `👷️worker-status/📜️script.ts` — machine and account state outside the tree: `realPorts`, `runWorkerStatusScriptV1`
- `👷️worker-status/🟨️accounts.mjs` — machine and account state outside the tree: `runAccountsCommandV1`, `readAccountsSaltV1`, `publishAccountsV1`
- `👷️worker-status/🟨️identity.mjs` — machine and account state outside the tree: `runCommandV1`, `publishIdentityV1`
- `👷️worker-status/🟨️status.mjs` — machine and account state outside the tree: `processAliveV1`, `graphicalSessionV1`, `serveWorkerStatusV1`, `launch`, `shutdown`, `answer`
- `👷️worker-status/💓️life/🟦️.ts` — machine and account state outside the tree: `workerStatusEpisodeV1`, `clearWorkerStatusEpisodeV1`
- `👷️worker-status/🐧️linux/🟦️.ts` — machine and account state outside the tree: `place`, `proveLife`, `restore`, `rollbackWorkerStatusV1`
- `👷️worker-status/🤖️assistants/🟨️.mjs` — machine and account state outside the tree: `run`, `downloadPinnedV1`, `extract`, `move`, `onUserPath`, `prepareAssistantV1`
- `👷️worker-status/💽️storage/🟨️.mjs` — machine and account state outside the tree: `rule`, `runJob`, `readStorageV1`, `runLines`, `runCollect`
- `👷️worker-status/🪟️windows/🟦️.ts` — machine and account state outside the tree: `proveLife`
- `👷️worker-status/🍎️macos/🟦️.ts` — machine and account state outside the tree: `buildWorkerStatusClientV1`, `place`, `dropLife`, `proveLife`, `installWorkerStatusV1`, `rollbackWorkerStatusV1`

## Limits
- A CLI verb (quarantine, reassert) replaces without the daemon lock; a daemon that opens in that very moment would take the unfinished replace for a crashed one and put it back.
- Race tests exist for: apply (put, delete, change set), quarantine, reassert, the empty-directory removal. The other converted sites have no race test of their own.
- The scan pattern is `writeFile|appendFile|rename|unlink|rm|rmdir|mkdir|copyFile|cp|link|symlink|chmod|truncate|utimes(Sync)?(`, `open(..,"w|a|r+")`, `Bun.write`, `Bun.spawn`, `spawn`, `execFile`. It does not catch writes through a handle opened elsewhere, calls through an injected port under another name, or programs a spawn starts.
- No test yet fails on a new writer this list does not name.
