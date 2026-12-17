# Missing Cargo Exports Audit

Current peak-profile driver calls `cargoProfileOwnerV1(repoRoot, manifest)` expecting `{owner, kind}`. The current `cargoProfileSelectorsV1` in Cargo admission already derives both inline from `cargoWorkspaceForManifest` and workspace TOML metadata; extraction can share that logic.

Compiler ingress configuration and exact Cargo law call `recheckRepositoryCompilerStoreLaneV1(base, lane, invocation, control)`. Existing `requireRepositoryCompilerStoreV1(store, workspace, invocation, control)` validates store ownership but does not prove a specific lane remains live: current registration adds the lane view to the store owner map without lane-specific revocation. Lane-specific exact identity and callback lifetime are necessary.

Exact Cargo law also calls `withRepositoryCargoLaneSelectionV1(phaseOptions, base, lane, {...row, control: phase}, body)`. Existing `withRepositoryCargoPassInputsV1` owns adopted configuration selections and registry readers; `withRepositoryCargoInputsV1` can reuse them, but neither proves lane projection. `repositoryCargoConfigurationLaneArgumentsV1` already renders the held declared configuration against an exact lane and rechecks the missing lane witness before and after. A caller-owned continuation must bind the held selection to the live original base, lane, invocation, and descendant control rather than capture a fresh view under lane custody.

Six latest implementation manifests sampled included hash-verified rows for all three owners and both callers; none contained these names. For example `35950a5cfda11c79/dedad5cfbb3c1d011ab7d527942fd634a29f90a1017f2afae3de485e94d7632a.json` has no such caller names or exports. This supports a new caller/owner mismatch for those samples, not a claim about all historical seals. No source was changed.


## Profile Owner Extraction

Cargo admission now exports `cargoProfileOwnerV1(workspace, manifest)`, and its selector calls the same extracted workspace and metadata logic. Neutral schema cases and a SQLite comparison cover repository and isolated metadata; the repo test request remains queued with no verdict.


Focused repo-admitted Bun receipt `20261217T115115092Z-58791-1jtj2s` passed four tests and 38 assertions, including the neutral cases and independent SQLite/Python oracles. Rust parity was not compiled. The preceding unfiltered run passed these cases but failed an unrelated invocation-envelope test because direct Bun lacked its original Script invocation; this is not a full-suite pass.
