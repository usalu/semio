# Cargo workspace path escapes repository under a snapshot lane

## Symptom

`@semio-tech/framework-rs:generate:prototype` in `repo run @semio-tech/semio-tech-play:build` (snapshot lane) printed the Cargo.lock refresh lines and then
`error: Cargo workspace path escapes repository: <live>/🧰️framework/📦️packages/🦀️rust/Cargo.toml`, thrown by `physicalPlan` in `library/🗂️workspaces/🦀️cargo/🟦️.ts` (line 95), reached through `selectPlan` and `withCargoWorkspaceSelectionV1`.

## Trace

1. The throw is `relative(root, resolve(root, path))` leaving `root`: `path` is an absolute live manifest, `root` is the snapshot lane.
2. `withCargoWorkspaceSelectionV1(manifestRoot, request.manifest, ...)` is called by `withRepositoryCargoConfigurationV1` (`⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🚪️ingress/⚙️configuration/🟦️.ts`). `manifestRoot` is `sourceRootOfV1(request)`: the snapshot or overlay only when the manifest lies inside it, else `request.workspace`.
3. For this task `request.workspace` is the snapshot (`readNativeCallerAuthorityV1(...).repositoryRoot` in `🏃️process/🦀️cargo/🔌️provider/🟦️.ts`, the store that `captureCargo` of `📦️packages/🦀️rust/📜️script.ts` goes through). The manifest is `policy.manifestPath`, an absolute path built by `resolveCommandConfigurationV1` (`🔨️modules/🏃️process/🧭️routing/🎛️command/⚙️configuration/🟦️.ts`) from `resolve(selection.configuration)`, that is from the working directory of the command.
4. The working directory is the live one. `repo:script` delegates to Nx `run-commands`; Nx names the live checkout as its root (the machine root sweep put the Nx environment on the live root), so `cwd: "🧰️framework"` is `<live>/🧰️framework`. The Nx command runner (`runNxCommandSourceV1`, `⚡️caching/🚀️bootstrap/🔌️nx-plugin/📤️arguments/🟦️.ts`) then ran the command with `process.cwd()` and with `SEMIO_WORKSPACE_ROOT=context.root`, both live, while the invocation it carries (`projectBuildOrchestrationCapabilitiesV1`, original run caller) names the snapshot as repository root and the live checkout as `originalRoot`. The nested `repo ./📜️script.ts` therefore also loaded its code from the live tree (the failing frames are live paths).
5. Every manifest, configuration and cwd of a `repo:script` command is thus a live path while all consumers (`sourceRootOfV1`, `snapshotSourceV1`, `physicalPlan`, the Cargo lock refresh) compare it with the caller's snapshot root.

## Root cause

Not the machine root helpers themselves, but a missing source mapping: the sweep moved machine state (Nx environment and root) to the live checkout, and the Nx command runner kept using that live path as the command's source root. A snapshot invocation must read sources from its snapshot; the runner is the one place that turns "Nx root" into "cwd and workspace root of the command".

## Lock refresh owner

The refresh in the failing run was a consequence of the same live manifest: `ensureRepositoryCargoLocksV1` skips a manifest only when `snapshotSourceV1` finds it inside the snapshot, so the live manifest was refreshed (`cargo update` on the live `Cargo.lock`, which fetched `base64` online). With the manifest mapped into the snapshot the refresh resolves the lock of the snapshot lane copy (`workspaceRoot` is the snapshot), never the live tree. The live `Cargo.lock` is shown modified in `git status` (`MM`); the content change is not attributable to this ticket and should be reviewed by the dev. A refreshed lock stays a source change owned by whoever lands it, never by a snapshot run.

## Fix

- `📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts`: new `callerSourcePathV1(caller, path)`, the source counterpart of `callerMachineWorkspaceV1`: a path of the original checkout maps to the same place of the caller's repository root; the snapshot itself, foreign paths and live callers stay.
- `📚️library/⚡️caching/🚀️bootstrap/🔌️nx-plugin/📤️arguments/🟦️.ts` (`runNxCommandSourceV1`): for an object caller, the command runs in `callerSourcePathV1(capabilities, process.cwd())` and its `SEMIO_WORKSPACE_ROOT` is mapped the same way. Opaque (`exact: "original"`) invocations are untouched.

No compat layer; the provider, the ingress and the lock refresh need no change because their inputs are now consistently source paths.

## Tests

New `📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧪️tests/🏠️source-path/🟦️.ts`:

- `callerSourcePathV1` with a snapshot plus live caller (live root, sub-path, snapshot path, foreign path, sibling with common prefix, live-only callers).
- `runNxCommandSourceV1` with a `{workspaceRoot: lane, originalRoot: live}` invocation, cwd in the live project directory and `SEMIO_WORKSPACE_ROOT` live: the command observes the lane project directory and the lane root.

`repo test-file`: 2 pass, 0 fail (snapshot sha256:84f702162840).

Not run: the existing readiness test that drives `runNxCommandSourceV1` with an opaque invocation (its path was not resolvable by `repo test-file`; it was skipped). The opaque branch is a plain `typeof capabilities==="object"` guard.
