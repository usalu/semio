# REC result (wave 1213): recovery of the missing handoff functions

## Done: searched, nothing restorable, nothing restored
- Store journals (origins/*/segments, 60 segments): every put/base sha256 whose blob exists (59,296 distinct blobs) was scanned for the 10 symbols (rec-scan.py). Hits only in importers and text: m17 puts at 1797192357-1797192978 (handoff native/settlement/source, journal release test, wgpu state test, reservation tests, repo 🤝️state-transfer/🟦️.ts blob 5f2194b0, audits, products-read-reactor.ts) plus result-hdf.md and rec-scan.py itself. Every one only imports or calls the symbols. Live state-transfer file is byte-identical to 5f2194b0.
- Journal put history of the defining files (platform 🟦️.ts, state 🟦️.ts, state/📂️data, storage 🟦️.ts, repo opening 🟦️.ts, opening/🏪️store/🟦️.ts) has no version whose blob contains a definition: platform a3caac78 (m03), dfc17afb, 4d51ad73, 4ef0d55d; storage 1fe8e462; state c94d0fef, 954a5ac4, 0ec65115; store b1ffa276; all checked, 0 symbol hits. Earlier versions are not in the journal (folded at the 08:17 compaction) and their blobs are reclaimed.
- Git (read only): commits 73465778876 and ee3a328d0bc hold no definition either: the six defining files at both commits have no export of any of the 10 symbols (platform has only NativeImageMaintenanceCustodyV1); the handoff settlement file does not exist at either.
- Other copies: /private/tmp/claude-501/s/flight* sets (grep, no hit), live tree (grep, no hit), Spotlight (not indexed), the other store dirs (trash/tmp empty, deletes only manifests, sourcing-recovery is a sparsebundle of dependencies).
- Full raw grep over all 33 GB of store blobs (`grep -rl withNativePersistentStateCustodyProofV1 blobs`) was stopped by me after 45 min without a hit (progress not measurable, so NOT proven complete). Unreferenced leftover blobs are therefore not fully excluded; a hit would only be a blob without a journal path anyway.

## Restores
None. No file written in the live tree. No INSTALL REQUEST.

## Conclusion
The definitions of withNativePlatformImportedStateChildStorageV1, withNativePersistentStateCustodyProofV1, requireNativePersistentStateCustodyProofV1, NativePersistentStateCustodyProofV1, readCommittedPersistentDataDirectoryV1, releaseNativeStoragePersistentStateAllocationV1, NativeStoragePortV1.check, requoteReleasedRepositoryProductsChargeV1, withExistingRepositoryStrictCommandLeasesV1, inspectRepositoryProductsTransferChargeV1, withExistingRepositoryProductsReadV1 cannot be found in any journal-referenced blob, git, or flight set. They exist only as imports (m17 puts, 13 Dec ~14:45) and as audit prose, so they were most likely never in a synced file (written in an agent's uncommitted local tree). They must be implemented from the audit (lines 86-112, 238) plus the importers' call sites.

## Not done
Handoff stage/transfer/source tests and typecheck not run (nothing changed; they stay red for the reasons in result-hdf.md).
