ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H135/stage-1 (gate check pending (train); 3 files, edits made from live runs, not re-proved)
ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H135/stage-2 (gate check pending (train); 9 files, not re-proved)
ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H135/stage-3 (gate check pending (train); 1 file, not re-proved; typecheck of `options.leaseDirectory` scope in sweepReset function unverified)

# Result H135 (chunk 1, 53 files; stopped at the coordinator rule: no local runs)
Method: offload took only 6 files (no idle worker; the rest ran locally via `repo test-file`, offload=never, for files 1-39 of 53). Files 40-53 were NOT run or triaged (not done). A peer-in-flight module (`💾️storage/🍎️image/🔄️rotation`, untracked) breaks many files on workers (Cannot find module), so a worker verdict there is unreliable.

| file (area) | verdict | cause |
|---|---|---|
| warden containment fixture | stale fixed (stage-1) | product sets keepsProgress:true on granted subjects; oracle output written into fixture expects |
| native-build config capture | stale fixed (stage-1) | refusal is now RepoError process.execution.output-limit |
| storage fixed receipt | stale fixed (stage-1) | sliced product source now has timedPhysical + startNativeStorageVerificationPhaseV1; bound |
| receiver release | stale fixed (stage-2) | product calls holdsExclusiveInTaskV1; modeled binding added |
| native-build paths schema | stale fixed (stage-2) | schema pinned 1082 units, fixture has 1090 |
| native-build source shared engine | stale fixed (stage-2) | struct moved behind #[path] facade; follows it |
| inputs continuations | stale fixed (stage-2) | whitespace of getText |
| lease target callers | env fixed (stage-2) | whole-repo walk (243 s) exhausted 60 s budget; uses trackedFilesV1 |
| lease overlap | env fixed (stage-2) | used live .cache store as lease dir; private dir |
| units memo capture | env fixed (stage-2) | bare "cargo" hit repo shim; registeredToolExecutableV1 |
| component-pass stub (shared helper, fixes ~12 files: reclaim, parent, failures, retry, seal, jobs, closure, streaming, snapshot etc. and native-build/🧪️tests) | stale fixed (stage-2), unproven | product requires registered Cargo-profile owner; stub workspaces now placed in registered owner dirs ("hub" -> 🌎️hub) |
| process leases timeout-refusal | bug fixed (stage-3) | reset/🟦️.ts built Error("Resource lease timed out") instead of ResourceLeaseTimeoutErrorV1 |
| machine-state spelling | bug listed | 17 sites join(root,".cache"/".nx") outside resolver (list in test output) |
| storage dispatch, backends laws, statfs, lifetime | bug listed | peer rotation/shard work adds facade->image imports, process.platform, retired identifiers, statfs sites against pinned laws |
| path-envelope budget | bug listed | package semio-s-artifact-stdio-dwg-snapshot-objects-associativity is 257 chars; ticket R30/R25 payload paths >256 |
| runtime tests | bug listed | import.meta.dir in remote-execution sidecar beat; real-Node test needs repo manifests |
| leases order sites | not done | census pins (sites 174->188, unclassified native-storage-mapping, dynamic counts) need regeneration; script /tmp/h135-census.ts wrong policy path (policy is 🔒️leases/🧭️order/🔣️policy.json) |
| read-plan chunks, warden other, retention registry selection, compiler custody cancellation, hermetic etc. | not done | seen red, not analysed |
| files 40-53 | not done | never run |
