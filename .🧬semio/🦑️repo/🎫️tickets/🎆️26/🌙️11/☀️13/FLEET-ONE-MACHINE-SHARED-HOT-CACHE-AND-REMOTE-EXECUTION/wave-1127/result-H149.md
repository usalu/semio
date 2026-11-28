ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H149/stage-1 (gate check pending (train); docs only: the direct-tool-declarations law scans the live repo, so it could not be proven on a worker; build-guide.md: 76 `bun repo` -> `repo`, staffage README: the two direct vitest lines now go through `repo exec --`)
ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H149/stage-2 (gate check pending (train); proven on worker g1-m10 via a sibling scratch copy of the test dir: "serialized derivative claims cannot admit a storage writer" now passes; the other 4 tests of that file stay red for the cause below)

# Result H149 (chunk 2, successor of H136)
Fresh census of 49 files (offload, real runner): 0 green, 43 red, 6 no worker had headroom (service-invocation, bounded/image, admission/storage, unready/roles, import-edges/graph; rerun later).

## Live-store fence cluster: causes found (two, not one)
1. Tests that run under withBuildTestInvocationV1 get the checkout as their Original repository root, so repositoryCacheBudgetV1(checkout) hits the fence. Seam: repository.invoke(...) of privateRepositoryWorkspaceV1 (done for the one derivative test that needs no live data; stage-2). The other derivative tests, seal selection, admission/storage, nx/graph, exact/image read the REAL installed Nx generation (.nx/installation, .cache/b/l/m/data) of the checkout: they cannot move to a private repository by changing the invocation; they need a private installed-toolkit fixture (> 1 h, not started).
2. Product, not test: graphResourceLeaseDirectoryV1() / graphCheckoutRootV1() (graph/startup/lease-directory) derive the lease directory from the module location (the checkout), never from the Original's repository root. Every graph publication, transaction, seal and nx/graph test therefore reaches .cache/b/l/m/data of the live checkout and the fence refuses it, whatever invocation the test uses (proved: the H136 stage-1 transaction test on a worker still fails with the live lease path). Fix: derive the root from readNativeCallerAuthorityV1(readIssuedResourceControlCapabilitiesV1(control)).repositoryRoot at withGraphPublicationLeaseV1 and the startup lease callers, and for spawned script children; not started (touches the graph coordination core, cannot be proven without live product edits). private-repository-partition-has-readers is only a follow-up of the failed body (store left open), not an independent retirement bug.

## Table
| file | verdict | cause |
|---|---|---|
| derivative (sdk/capacity) | stale fixed (partial, stage-2) | serialized-claim test moved to repository.invoke; 4 other tests need the live Nx installation |
| publication, publication/transaction, seal, seal/selection, nx/graph (+deadline), exact/image, admission/storage | bug listed | cause 2 (lease directory) and cause 1 |
| laws/direct-tool-declarations | bug fixed (stage-1, unproven) + listed | build-guide.md and staffage README fixed; still red: runtime/node/native schema json line 101 declares program "rustc" (needs an allow entry or a declared tool name; law owner decision) |
| laws/cache-correctness | bug listed | repo-policy:verify-* targets declare whole-workspace Rust keys (**/Cargo.toml, Cargo.lock) |
| laws/language-catalogs corpus | bug listed | prose-literal budgets exceeded in cargo/preparation, testing/genuine-birth, slice-lab (peers' prose), one default-language in slice-lab/script.ts |
| laws/test-store-isolation | bug listed | 36 test files reach the live store (scanner lists them); same migration as the cluster |
| laws/indexed-generated-output | listed, not touched | needs git rm --cached of flow/wasm/browser/declaration/generated/.d.ts (git rule) |
| laws/service-invocation | not run | no worker headroom |
| 🔮️oracle | bug listed | NxScript.run now needs this.invocation, createIssuedResourceControlV1, withRepositoryCompilerRuntimeEntriesV1, projectOwnedNxProcessEnvelopeV1, withNxToolingUseV1, readBuildCountersV1, nxCacheEnvironmentV1, withRepositoryNxStorageV1 and dynamic imports; the Function-extraction cannot stub them (> 1 h rebuild: drive runWithPreparedToolingStore with a faked store/phase instead) |
| anchor | env | worker host: "Case-sensitive host filesystem required for a directory partition" |
| headroom | env | hdiutil resize status 35 on the worker |
| native-dependencies, fleet-fetch, scratch, windows, cross-root, metadata, native ledger law, pruning history | env | wasm-bindgen 0.2.129, nested workspace, rustup default, /$bunfs, stray cache roots, missing .nx/workspace-data |
| task-child, waiter, artifact-source, import-edges (authority, paths, context), outputs, owned-execution, original-control, native-orchestration test-body, selection | not done (original custody) | lane H145 owns |
| remaining assertions (inference, observation, provider, resume, roles/unready, wasm policy, managers neutrality ratchet, tools, cargo units, wait) | not triaged | out of budget |
