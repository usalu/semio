# Launcher build grant: why large rustc units were refused, and the fix

## Cause
- A direct `repo run` is the holder of a growable grant: `withHostCapacityV1` hands its body `grow`/`shrink` (`growInPlace`), and the executors of the run ask it to grow (seen 512 MB to 7254 MB). The broker follows that live grant (`liveParentMemoryAllowanceBytes`).
- `withMcpBuildCapacityV1` made the launcher the holder of a retained `command` grant and put `SEMIO_HOST_CAPACITY_GRANT`/`_PLAN` in the environment of the child `repo run`. The child then took the "inherited" branch of `withHostCapacityV1`: a nested invocation runs under the holder's grant and never grows it. The launcher itself runs no executor that calls `grow`, so the grant stayed at its initial 2048 MiB and every unit above that was refused.

## Decision: option (a), the child acquires and grows its own grant
- A child `repo run` is a complete run. Giving it no grant removes the special case; option (b) would need the launcher to host a grow endpoint for work it does not execute.
- The warden concern does not apply: `unadmittedWardenRootsV1` treats a tree as admitted when its root is a grant holder or waits in the gate queue. The child `repo run` is exactly that (queued, then holder), so the on-demand build is no longer unadmitted.
- `withMcpBuildCapacityV1` stays only for work the launcher process does itself (the in-process native publication build and `ensureRootDependenciesV1` in `dev mcp stdio`), where the launcher is the executor and the grant is the right shape.

## Changes
- `mcp/📡️stdio/🎟️capacity/🟦️.ts`: new `mcpBuildChildEnvironmentV1` removes the grant, plan, phase-mark and handover variables (names read from the host-capacity schema Protocol); docstring of `withMcpBuildCapacityV1` narrowed to in-process builds.
- `mcp/📡️stdio/📦️component-models/🚀️child/🟦️.ts`: `buildMcpComponentModelV1` passes the stripped environment to the child, so even a launcher started inside a held grant builds as a top-level run.
- `mcp/🟦️.ts`: the on-demand model build no longer wraps in `withMcpBuildCapacityV1`.
- `repo/.../commands/🛠️dev/🟦️.ts`: the staging of non-binary targets (a `repo run` child) runs outside the grant (only `ensureRootDependenciesV1` stays admitted) with the stripped environment; the native publication build stays under the retained grant.
- Tests: child `🧪️tests/🟦️.ts` and `🔣️.json` (grant variables removed, other variables kept, launcher no longer wraps), capacity test for `mcpBuildChildEnvironmentV1`.

## Tests (`repo test-file`)
- capacity tests: 3 pass. component-models child tests: 11 pass. No cargo or component build was started.

## Open
- The failed 47 min build must be re-run by the owner once the host is free; not verified end to end here.
- Builds of one launcher are no longer serialized by the launcher queue; the machine-wide gate queue orders them.
