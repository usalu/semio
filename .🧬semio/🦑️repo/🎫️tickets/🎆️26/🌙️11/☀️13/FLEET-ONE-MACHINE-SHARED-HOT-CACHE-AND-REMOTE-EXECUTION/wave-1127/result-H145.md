ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H145/stage-1 (gate check pending (train); proven green on workers via proof overlay)
ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H145/stage-2 (gate check pending (train); context 13/13 and paths 10/10 green on workers via proof overlay)
ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H145/stage-3 (gate check pending (train); proven green on workers via proof overlay)
NOT ready: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H145/stage-4 (configured, nx/outputs, bounded/image: Original now private-root, first custody error gone, but not green on a worker: overlay artifacts (createRequire of relative .mjs), 'Funded Nx socket endpoint byte limit exceeded', outputs namespace-pool toEqual; land only after a re-run through the real runner)


# Result H145 (Original custody, all chunks) - in progress
Skipped (staged by others): cargo execution (H137), exact-cargo-laws + clean-ticket-runs (H139).
Helper: owned-execution/tests/original/ (withRepositoryOriginalV1: genuine envelope via createScriptProcessEnvelope + withScriptProcessEnvelope, spy on advanceScriptInvocation).

| file | verdict | cause |
|---|---|---|
| owned-execution tests | stale fixed (stage-1) | hand-built ScriptInvocation literal refused; genuine Original; line cap is typed RepoError output-limit |
| owned-execution original-control | stale fixed (stage-1) | same |
| native-build read-plan chunks | stale fixed (stage-3) | withFile needs maximumReadBytes=chunk |
| cargo original-control | stale fixed (stage-3) | owned command cancels with typed RepoError cancelled; own-signal cancel no longer closes the Original, isolated test made plain |

## Graph domain (stage-2) and private-repository Original (stage-4)
Helper: `⚡️caching/🧪️tests/🔗️import-edges/🪪️dataset/🟦️.ts` (withImportEdgeDatasetV1: scratch source in the private graph repository beneath a genuine Original inference dataset; retired afterwards).
Existing shared helpers reused (not duplicated): `privateRepositoryWorkspaceV1().invoke` (Original rooted at the private root), `privateGraphWorkspaceV1`.

| file | verdict | cause |
|---|---|---|
| import-edges/context | stale fixed (stage-2), green on worker 13/13 | data directory is now writer custody of a dataset, NX_WORKSPACE_DATA_DIRECTORY gone |
| import-edges/paths | stale fixed (stage-2) | env-chosen data directory removed: arbitrary-length-directory admission vectors kept as corpus checks (independent utf16/256 oracle), product assertion moved to the real dataset root; "oversized authority" case unreachable (private repo guarantees fitting depth) and replaced by a cold/warm source-facts law |
| configured, nx/outputs, bounded/image | stale fixed (stage-4) | test passed `repository.root` (private) with the checkout-rooted Original of `withBuildTestInvocationV1`/`receiveScriptProcessInvocation`; now `repository.invoke` with a finite 150 s budget |
| import-edges/authority, production-cache-input-boundary | not done | patched Nx refuses its cache directory without SEMIO_NX_FIXED_STORAGE/NX_CACHE_DIRECTORY; `declareNxOracleNamespaceV1` import did not help on a worker, and authority then needs a live native graph namespace (`requireNxGraphNativeDirectoryV1`); reverted |
| workspace-negation-closure | bug/decision listed | (1) throwaway-workspace Nx planner now needs the semio graph authorizers ("Original native graph storage owner required", patched `.nx/installation` too): third-party oracle unreachable standalone; (2) `nx.json` namedInputs `testSourceExclusions` and `schedulingSourceExclusions` are bare negation lists, flagged by the closure law (decide: law allows pure exclusion building blocks, or close them); (3) `cacheInternals.projectInputs(.., checkoutRoot)` needs writer custody for the checkout (not constructible) |
| waiter, task-child | env | need SEMIO_NX_TOOLING_IDENTITY of the suite route (not provided to a bare file run) |
| artifact-source | not done | real Nx run in a throwaway workspace; `requireOwnedWorkspaceV1` demands the workspace inside the owned repository root |
| native-orchestration test-body (9) | not done | extracted-function mocks pass a structural ScriptInvocation to the real `scriptCompilerAdmissionControlV1`; needs a genuine Original threaded through the 9 variants |
| seal/selection, inference tests, optional-cache, build-producer, build/execution, go-plan overlay, original-input, rust-divergence-callback | not done | optional-cache: nested withScriptProcessEnvelope must preserve its parent; original-input: Rust source no longer matches 5 evidence gates (source-shape law, product moved); rust-divergence: compiler ingress needs repository launcher and enforcing store; others untriaged |
