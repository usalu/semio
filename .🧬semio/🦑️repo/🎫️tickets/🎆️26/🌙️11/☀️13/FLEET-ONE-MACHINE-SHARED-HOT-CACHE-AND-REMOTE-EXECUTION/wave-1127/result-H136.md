# Result H136 (chunk 2, 54 files) - cut short by the no-local-gate rule

ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H136/stage-2 (gate check pending (train); edits NOT yet proven green on a worker: offload runs the live copy, so they could only be proven on the overlay, which the coordinator rule now forbids)
NOT ready: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H136/stage-1 (transaction test moved to repository.invoke with a 120 s budget; the live-store refusal is gone, but the overlay run still failed: 1 pass, first test fails after the store is retired with private-repository-partition-has-readers; not solved)

Census (offload, real runner, 14:40-15:20): 1 green now, 53 red. Method: census in W/🗑️generated/H136 (census.jsonl, sum.py).

| file group | verdict | cause |
|---|---|---|
| caching/🚀️bootstrap/🛠️tools/🔰… jobserver/🚦️pool | green now | passes on the runner |
| 🎛️commands/🪁️typecheck tests | stale fixed (stage-2) | schema is draft-07, test used Ajv2020; now plain Ajv |
| bootstrap/📦️dependencies tests | stale fixed (stage-2) | refusal text is now "accepts --all or one or more --scope <owner>" |
| sdk/…/🪟️live-recipe | stale fixed (stage-2) | lock refusal text is tool neutral; assert the real en/de text |
| bootstrap/🔌️nx-plugin/…/🦀️native-dependency-closures | stale fixed (stage-2) | extractor lacked missingManifestV1; refusal now also names the dependant, compared after stripping it and asserted present |
| 15 files, first census pass | env, transient | peer was creating 🔄️rotation facade (Cannot find module); rerun showed the real reds |
| graph/📤️publication tests, …/📦️transaction, seal tests, admission/💾️storage, sdk/🎟️capacity/📤️derivative, process/🦀️cargo/🎯️exact/🍎️image, nx/📦️graph tests (+⏱️deadline) | not done | live repository store fence: tests use withBuildTestInvocationV1 (live Original); needs repository.invoke(body,{maximumElapsedMilliseconds}) (shared fix, see stage-1), then partition-has-readers on retire |
| ⚡️caching/🧪️tests/🛑️coordinator/🔮️oracle | bug listed | test extracts NxScript source; run() now needs this.invocation, withRepositoryCompilerRuntimeEntriesV1 etc. (rebuild over an hour) |
| process/🎛️owned-execution tests + 📥️original-control | not done | hand-made ScriptInvocation; product needs a live issued Original (birthOf); needs receiveScriptProcessInvocation with per-case control |
| Original-custody group (waiter, bounded/🍎️image, task-child, selection, authority, artifact-source, import-edges 🔁️context/📁️paths, native-orchestration test-body) | not done | need SEMIO_NX_TOOLING_IDENTITY / artifacts / Original envelope that the suite row does not grant |
| laws/📇️indexed-generated-output | bug listed | git index holds flow/wasm/browser/declaration/generated/🟦️.d.ts; needs git rm --cached (no git writes allowed) |
| laws direct-tool-declarations, cache-correctness rules, language-catalogs corpus, service-invocation | not done | repo-wide law violations from peers' product/doc changes (build-guide cache lines, whole-workspace Rust keys, slice-lab prose, test-file/🏃️run createBuildBootstrapCapabilitiesV1) |
| import-edges/🏛️graph, ledger/⚖️law/🌐️native, nx/🏖️scratch, cross-root, metadata, windows, fleet-fetch, native-dependencies, pruning/📜️history, tools tests, unit-cache | not done (env) | needs .nx/workspace-data, git index/stray cache, rustup default, case-sensitive FS, wasm-bindgen 0.2.129, sandbox gone |
| remaining assertion reds (inference, outputs/observation, provider, resume, roles, units, wasm/🔣️policy, headroom, wait, anchor) | not done | not triaged |
