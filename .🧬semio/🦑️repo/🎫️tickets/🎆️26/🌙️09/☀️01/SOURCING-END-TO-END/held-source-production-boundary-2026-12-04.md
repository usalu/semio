# Held Source Production Boundary

## Finding

The requested consumed Host source contract cannot be wired narrowly with the current producer APIs. The release-only `snapshotSourceRoot` branch of `withBuiltLocalHubHostV1` checks and holds the managed snapshot and builds the Hub from it, but `withLocalHubHostStorageV1` records only the live repository workspace. The materializer aliases that workspace to `repoRoot` for both source reads and authority-bearing storage and compilation operations. Candidate Hosts also inherit the executable and environment without any source custody.

The source distinction extends beyond descriptor and closure reads. `produceFreshComponentV1` requires `sameCallerCheckoutV1(authority.original, repoRoot)` and uses that same root to find manifests, build the descriptor emitter, build component closures, read completed models, capture semantic inputs, and resolve WIT tooling and artifact storage. Its existing `freshComponentCompilerManifestV1` can recognize a compiler-origin managed snapshot, but that is an observation check, not an API that selects the explicitly held snapshot. Simply passing the snapshot as `repoRoot` would either violate the original checkout assertion or alter storage and process authority; changing only direct source reads would leave component and descriptor production on live sources. A retained but unused Host field would falsely imply end-to-end custody.

`requireCheckoutSnapshotRootV1` checks the recorded receipt, origin, rows digest, and snapshot name; it is not the full `verifyCheckoutSnapshotV1` byte verification. A robust source capability must specify when physical snapshot contents are verified, preserve the snapshot hold and control through every consumer, and reject changed source rather than relying on a path or receipt alone.

## Suggested decomposition

1. Introduce an issuer-owned held-snapshot capability with verified root and digest, explicit lifetime, original invocation and control binding, and byte rechecks at consuming boundaries. Preserve it through candidate Host scopes while leaving live workspace, data, and publication authority distinct.
2. Thread that capability through component closure, descriptor emitter and model production, source observation, and plugin module derivation; independently preserve the original workspace for artifact stores and issuer checks. Bind completed producer provenance to the same snapshot.
3. Switch every materializer source read and producer to the retained source capability together, including Cargo manifests, dependencies, lockfile, toolchain, codec selection, and module sources; retain the ordinary live-origin behavior unchanged.
4. Exercise the language-neutral and third-party-validated scenarios specified in `held-native-context-fixture-design-2026-12-04.md` against genuine issued scopes and actual producer receipts. A disposable controlled workspace and permitted isolated production processes are needed for the discriminating live-workspace mutation and publication tests.

## Scope and evidence

Read-only inspection of `🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts`, `🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🟦️.ts`, the checkout snapshot implementation, and `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏭️fresh-component/🟦️.ts`. No production code, existing process, build, source artifact, credential, or live workspace was changed. No runtime test was claimed: exercising a genuine Host and catalog producer requires the prohibited build and process operations, while a mocked or source-text-only test would not resolve the custody question.
