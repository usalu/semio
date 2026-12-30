# Native land gate evidence

Managed run: 20261230T080638951Z-20342-237hki, stage id ifc-roundtrip. Evidence read from its output.log and stage.json on 2026-12-30. The managed receipt was still running and unverified when inspected; these are observed gate results, not a landing verdict.

## Findings

- The preliminary live-tree Cargo manifests and library imports checks report NOT RUN with unknown-placeholder:passed:count. The language catalog renderer rejects extra placeholders at 🧰️framework/🔨️modules/🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts:79. The observed message alone does not establish a failed gate or identify the mismatched caller and catalog. Do not weaken placeholder validation without identifying both.
- The live-tree tool check was NOT RUN and the staged tool-check reported NOT VERIFIED: the captured source image refused a require of typescript, reported as required by package.json. The logged importer diagnostic is truncated. The run did not establish the owning computed import site or prove whether the package was absent or the capture closure omitted it. Fleet tooling owner should inspect the complete capture and its authorizer before changing the registry.
- The explicit early-stop reason was limits: FAILED, with seven OVER lock consistency findings; Rust was skipped because limits failed first. The IFC test unit source bytes (251420 / 262144) and source file count (29 / 32) were NEAR, not OVER. The rust-workspace probe was also skipped after a Cargo ingress error; it remains unverified.
- Independent read-only live check: repo limits on the IFC 4x3 package Cargo.toml with --json returned the same seven OVER lock findings and the same two NEAR findings. The stage manifest has six entries. Its only Cargo.toml change adds an editor-roundtrip test target; dependency declarations are unchanged. The seven mismatches therefore already exist in the live IFC workspace and are not introduced by the staged manifest.
- Those findings concern the IFC workspace Cargo.lock versus shared derived-replay, media and views manifests: missing replication-ids, missing media-ingress member and edge, three stale media edges, and missing window-transient edge.

## Narrow next action

The owner of the stage can run repo stage lock <stage> --language=en. According to repo stage lock --help, it regenerates offline the locks of workspaces affected by staged manifests in the overlay, checks lock resolution, and stages the locks; Ctrl-C stages nothing. The IFC manifest is already staged, so --stale is unnecessary to select its workspace; --stale additionally selects every stale workspace. Inspect the resulting paths and lock diff, then rerun the normal landing once acceptance and ownership permit. This was not executed here, and a successful lock regeneration or landing is not claimed.

The placeholder and TypeScript capture issues remain separate fleet-tooling investigations. No ordinary source, stage, lock, registry, or landing mutation was made during this investigation.
