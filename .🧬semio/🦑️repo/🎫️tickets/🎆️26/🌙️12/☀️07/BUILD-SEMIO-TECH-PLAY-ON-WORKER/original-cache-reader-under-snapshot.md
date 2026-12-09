# Original cache reader unavailable under a snapshot lane

## Symptom

Nx failed with `Bounded live graph reader admission required at <live>/.cache/b/n/m/<hash>/native/m (the reader pool stopped after an earlier read failed): first failure: Required original cache reader unavailable`.

## Trace

- Consumer: the Nx graph plugin (`graph-pin`) calls `withReceivedNxGraphTaskV1(workspaceRoot, ...)` and then `withRepositoryBuildGraphPublicationV1(workspaceRoot, ...)`, which ends in `withRequiredRepositoryCacheStoreConsumerV1(root, "graph", ...)`. `workspaceRoot` is `NX_WORKSPACE_ROOT`, which is the root of `NxScript` (`this.root`), i.e. the live root.
- Issuer: the Nx child opens its graph reader in `withOriginalNxGraphNativeStorageV1`, which issued it for `callerRepositoryRootV1(original.capabilities)`, the capabilities' `workspaceRoot`, i.e. the snapshot (`projectOwnedNxProcessEnvelopeV1` copies `role.workspaceRoot`).
- The consumer matches held stores by `candidate.workspace===workspace&&candidate.id===id` (strict string equality). Issuer workspace (snapshot) differs from consumer workspace (live), so no owner matches and `Required original cache reader unavailable` is thrown. The refusal wrapper in `nx/graph/reading/refusal` only reports it as first failure of the reader pool.

Cause: snapshot-versus-live workspace mismatch between issuer and consumer. Not a missing registration (the reader is issued, `kind` is `reader`).

## Fix

`nxGraphReceivedStoreRootV1(workspaceRoot, capabilities)` in `library/caching/storage/enforcement/nx/graph/🟦️.ts` requires `workspaceRoot` to be the caller's checkout (`sameCallerCheckoutV1`, snapshot or original) and returns `machineRootOfV1` of the caller. `withOriginalNxGraphNativeStorageV1` issues the received graph store for that root, like the other Nx storage issuers (`withRepositoryNxStorageV1`, `withOriginalNxFixedCacheV1`), so issuer and consumer agree on the machine root.

## Test

`nx/graph/🧪️tests/🏠️received-root/🟦️.ts`: snapshot `workspaceRoot` plus live `originalRoot` yields the live root for both admitted roots, refuses an unrelated root, and keeps a live caller unchanged.
