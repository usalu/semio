# Snapshot bootstrap root fix (verification)

## Finding
`buildBootstrapRootV1` (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/🟦️.ts`) already accepts both issued roots via `sameWorkspaceCheckoutV1({workspaceRoot,originalRoot},requested)` and returns the original (live) root for machine state. The old code (still visible in the 🌙️10/☀️18 verify2-g-tools copy) required `resolve(workspaceRoot)===resolve(root)` and ignored `originalRoot`, which is the reported failure. Another agent's fix (file mtime 14:22) postdates the worker-play findings note (14:19). No further source change was needed.

## Trace
- Callers of `ensureBuildEnvironmentV1`: only `ensureTaskDependenciesV1` (`🏗️build/⌨️command/🏃️task/🤝️shared/🟦️.ts`) with the command `root` and `invocation=parent`.
- `readOwnedBuildInvocationV1` (same `root`, same `sameWorkspaceCheckoutV1` law, `declaredCapabilitiesV1` keeps `originalRoot`) runs earlier in `withRepositoryCommandEnvironmentV1`, so any invocation reaching bootstrap is already accepted by an identical check. Issuers (`createNativeBuildCallerCapabilitiesV1`, `readBuildAuthoringCapabilitiesV1`, nx envelope) set `originalRoot` from `frozenOriginOfV1` in a lane: no side drops it.
- The logged failure (line 2411 of the b7fa2409 log) came from a lane whose captured source predated the fix; a rerun is needed to confirm end to end.

## Tests
Existing fixture `bootstrapRoots` in `🏗️build/🚀️bootstrap/📦️parsers/🧪️tests/🔣️.json` plus test "Bootstrap binds a snapshot lane and its original to the live machine checkout and refuses every other root": snapshot-lane workspace=/lane original=/live requested /live and /lane -> /live; /other, missing workspace, non-string original -> refused.
Result: `bun test ./🟦️.ts -t "snapshot lane"` passes (1 pass, 6 expects). Full file: 3 pass, 1 skip, 1 fail; the failure ("actual issued bootstrap parser readiness avoids repeated whole workspace synchronization") is a native-build storage cleanup refusal unrelated to the roots.
