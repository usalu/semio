# 🔎️ GIS prototype: snapshot-root escapes in the native build (two sites)

Log: `gis3.2.txt` (scratchpad). Command snapshots (`~/.l/3f08/s/repo-N`, "lanes") run as sourceRoot/implementationRoot with `originalRoot` = the checkout.

## 1. native-transpile: "Retained Cargo source checkout required"

- `native-transpile/📜️script.ts` passes `sourceRoot = this.implementationRoot` (the lane `repo-2`) and `workspace = original` to `buildAdmittedCargoArtifactsV1`.
- `withRepositoryCargoArtifactPlanV1` then called `repositoryCargoSnapshotEnvironmentV1(source, root)`, which only accepts a *checkout snapshot* (`checkoutSnapshotOfV1`: `<state>/s/<12 hex>` with an in-tree receipt). A lane is named `repo-2` and carries its receipt beside it, so the proof fails. The escape message in the task text belongs to site 2; this site never reached it.
- Fix: new `repositoryCargoSourceEnvironmentV1(caller, source, origin)` in `⚡️caching/📦️artifacts/🏗️native-build/🟦️.ts`: no environment for the checkout itself or for the caller's own issued snapshot (`sameCallerCheckoutV1`, the one checkout-roots law, identity read from the issued capabilities); every other directory still needs the retained-checkout proof.

## 2. describe-rs (and every first compile): "Cargo workspace path escapes repository"

- `schedulerCargoSelectionV1` builds the scheduler manifest from `import.meta.url`, i.e. inside the lane when the code runs from a snapshot. `prepareRepositoryCargoSchedulerV1` passed `workspace` = original and no `sourceRoot`, so `sourceRootOfV1` fell back to the original and `withCargoWorkspaceSelectionV1(original, <lane>/…/🎟️admission/📦️packages/🦀️rust/Cargo.toml)` threw in `physicalPlan`.
- It surfaced inside the describe-rs emitter prerequisite rebuild ("Descriptor emitter is stale ... Cargo.lock"): that rebuild is the child `build` that prepares the scheduler first. The staleness itself (63 changed sources) is expected after edits; only the rebuild failed.
- Fix: `🧰️native-helpers/🟦️.ts` passes `sourceRoot: readNativeCallerAuthorityV1(invocation.capabilities).repositoryRoot` (the caller's issued root; equal to the workspace when live, so nothing changes there). `sourceRootOfV1` still falls back to the workspace for manifests outside it. Its docstring no longer claims the scheduler stays on the live tree.

## Sweep

All `escapes repository` throws: `🗂️workspaces/🦀️cargo/🟦️.ts` (4: physicalPlan, selectPlan, test configuration, line 55), native-manifests / project-assembly (graph, workspaceRoot-relative inputs, no caller paths), `🏗️build/📥️inputs/🦀️resolution`, normalization/path, mutation-tree. They are containment checks against the root their caller passes; the only caller passing a mixed pair was the scheduler selection. Other `schedulerCargoSelectionV1` users (`🧩️component-pass`, `buildSchedulerV1`) use the manifest as given with `cwd` only as base for `--manifest-path`, no relativization.

## Tests

`⚡️caching/📦️artifacts/🏗️native-build/🧪️tests/🧊️caller-source/🟦️.ts`: own lane / checkout need no proof; foreign dir still refused; lane manifest resolves against the lane (`sourceRootOfV1`, `cargoWorkspaceForManifest`) and throws the escape error against the original.

## Verification status

- Reproduction attempt 1 (`repo run @semio-tech/os-plugin-describe-rs:build:prototype`) was cancelled by its own 580 s timeout while still in `graph.host.plan` (host memory/graph-read contention), before reaching the cargo steps; no failure from the fixed sites.
- `repo test-file` of the new test queued on memory admission.
- GIS restarted: `🐚️run-until-settled.sh semio-hub-gis-component:component:prototype <scratchpad>/gis4 6` (logs `gis4.N.txt`, `gis4.attempts`, `gis4.exit`); its result is the end-to-end check of both fixes.
