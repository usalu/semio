# Nx artifact directory under a snapshot lane

## Symptom

`repo run @semio-tech/semio-tech-play:build --exclude-dependencies` (snapshot execution source) failed with
`Original Nx artifact or network selection changed: artifacts <snapshot>/.cache/b/r/m/u/l/d/t against <live>/.cache/b/r/m/u/l/d/t under <live>`.

## Root cause

Thrown in `nativeNxChildEnvironmentV1` (`library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️caller/🟦️.ts`).
The Nx caller capabilities were issued by `createNativeNxCallerCapabilitiesV1(root = snapshot root)`, which derived
`CARGO_TARGET_DIR` through `canonicalArchitectureEnvironment(root, ...)`, so `native.artifactDirectory` was absolute under the
snapshot. The verifier ran with the live root and recomputed the canonical directory under the live root. The two
differ, so the guard fired. The same class of derivation (cache path joined onto the snapshot root) existed in:

- `createNativeNxCallerCapabilitiesV1` (issuer, Nx)
- `nativeNxChildEnvironmentV1` (verifier, Nx; also `resolve(root, artifactDirectory)`)
- `createNativeBuildCallerCapabilitiesV1` (issuer, build)
- `readBuildAuthoringCapabilitiesV1` (`resolve(workspaceRoot, artifactDirectory)`)
- `buildTaskEnvironmentV1` (verifier, build task)

## Fix

One shared helper `machineRootOfV1(caller)` (`{workspaceRoot, originalRoot?}` -> `resolve(originalRoot ?? workspaceRoot)`),
added next to `sameWorkspaceCheckoutV1` in `frozen-origin/🟨️.mjs`, its `.d.mts` and the `.ts` re-export.
Machine state and caches (Cargo target and build directories) now always resolve against the live machine root:

- issuers use `frozenOriginOfV1(root, env) ?? root`;
- verifiers use `machineRootOfV1(capabilities)`, so the result no longer depends on which of the two admitted roots
  (`sameWorkspaceCheckoutV1`) the caller happens to pass;
- `buildBootstrapRootV1` (`build/🚀️bootstrap/🟦️.ts`) now delegates to the same helper instead of its own
  `originalRoot ?? workspaceRoot`.

Audit of the remaining Cargo-directory consumers on the execution path (`🏃️process/🦀️cargo/🔣️policy`,
`🏃️process/🦀️cargo/🏃️execution`, `build/🛰️service`): they receive the absolute canonical `CARGO_TARGET_DIR` /
`CARGO_BUILD_BUILD_DIR` from the issued environment (env override wins over the repository config), so they follow the
fixed value; no further change was needed.

## Tests

- New: `a snapshot lane issues and verifies Nx artifact directories against the live machine root` in
  `library/⚡️caching/🚀️bootstrap/🔌️nx-plugin/📤️arguments/🧪️tests/📥️native-caller/🟦️.ts`: distinct snapshot and live roots with a
  verified receipt; asserts `originalRoot`, the artifact directory under the live root, success of the verifier from both
  roots, and refusal of an unrelated root.
- That file: 18 pass, 1 fail. The failing test (`actual native owner process receives original build mode policy and
  deadline`) stops with "A test reached the live repository store ... privateRepositoryWorkspaceV1" in
  `repositoryCargoPreparationStorageV1`; it does not touch the artifact-root derivation (not verified against a baseline).
- `frozen-origin/🧪️tests/🟦️.ts` (6 pass) and `build/📥️caller/🧪️tests/🏭️nx-executor/🟦️.ts` (1 pass).
