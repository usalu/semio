# IMP result (lane IMP, 14 Dec)

## Done
- Platform: withNativePlatformImportedStateChildStorageV1 (exclusive writer-lease prepare, then ordinary child open); NativeExistingImageReadV1.recheck.
- State owner: NativePersistentStateCustodyProofV1, withNativePersistentStateCustodyProofV1, requireNativePersistentStateCustodyProofV1.
- State data: readCommittedPersistentDataDirectoryV1; ordinary admission refuses transfer artifacts.
- Storage: closed journal event persistent-state-released (schema + TS projection), releaseNativeStoragePersistentStateAllocationV1, optional NativeStoragePortV1.check.
- Records: writePersistentStateRecordV1 now validates against an allow-list (State Intent/Binding/DataBinding/HandoffIntent/HandoffCharge(new)/HandoffAcceptance/HandoffNativeReceipt, data TransferMarker, settlement, source release record, source removal intent).
- Import prepare: creates the image namespace directory directly under the root when absent.
- Repo: requoteReleasedRepositoryProductsChargeV1, withExistingRepositoryStrictCommandLeasesV1, inspectRepositoryProductsTransferChargeV1, withExistingRepositoryProductsReadV1.
- Test fixes: stage test artifact policy 3/4 of filesystem (destination capacity), remount stub, data test cast.

## Design choices
Release is a closed journal event; lazy import breaks storage<->state cycle; check? optional on port; Products requote only through authorizer-owned path (3 checks); inspection dispositions below-policy/matches-policy/above-policy.

## Verified by
Pass: storage journal release (2), handoff (8), publication (1), markers (1), reservation proof (3), data (4). Remount re-run not confirmed after stub fix.

## Not done
- Stage test (real hdiutil) still fails: now reaches 37 expects, then ResourceLoanDeadlineExhausted in retryConcurrentChildChangeV1 (cleanup/command:191) after ~160 s; needs a deadline/budget look.
- Repo state-transfer darwin test not run.
- Narrow typecheck not 0: remaining errors are in other lanes' test files (identity, receipt, reset, reservation darwin env typing, recovered, journal release.ts typing) plus existing/ cast just fixed (unverified).
- Rust projection of persistent-state-released and Python oracle not done (no cargo before FLIGHT 79 LANDED).
