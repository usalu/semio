# Hub live release CAD gate refusal (run 20261214T044103164Z-35924-3875xc)

## Root cause
Only the selection coordinate failed. The gate in `🌎️hub/🧪️testing/🎛️run/🚪️acceptance/📜️script.ts` read `authority.original.selection` and required `["repo","run","os-hub-ts:test-authenticated-cad"[,"--configuration=release"]]`. A `repo:script` task does not run under the `repo` caller. Nx starts it, and `projectOwnedNxProcessEnvelopeV1` (`🏗️build/🔧️tools/🧶️nx/📨️envelope/🟦️.ts`) rewrites `selection` to `["nx", ...nxArgs]`. The run's own log shows the Nx command `nx run os-hub-ts:test-authenticated-cad --configuration=release --parallel=1`. The child authority therefore carried `["nx","run","os-hub-ts:test-authenticated-cad","--configuration=release","--parallel=1"]`. The `repo` request is not kept in the Nx child (its `launches` hold only Nx launches), so the old predicate could never pass. The previous law only checked the root `repo` caller and never reached the Nx child.

## Probe evidence (`hub-cad-gate-probe.ts`, plain bun, no 45 min run)
It mints the repo caller, projects the Nx child envelope and births the Nx child environment, then reads `readNativeCallerAuthorityV1`. Observed:
- role: `build-orchestration`
- selection: `nx run os-hub-ts:test-authenticated-cad --configuration=release --parallel=1`
- buildMode: `release`
- repositoryRoot, codeRoot and sourceRoot: all equal the realpath of the repo root (sourceRoot defaults to workspaceRoot, not a snapshot)
- `SEMIO_SOURCE_SNAPSHOT_MODE`: `off` (passed through)
- `SEMIO_SOURCE_SNAPSHOT`: unset
- `HUB_CAD_ROOT_E2E`: passes through (the Nx environment policy only excludes task-only variables).

## Fix
- `🚪️acceptance/🟦️.ts`: `liveReleaseSelectionAcceptedV1` now accepts exactly `nx run os-hub-ts:test-authenticated-cad [--configuration=release] [--parallel=<positive int>]`. `repo` forms, other configurations, extra arguments and other targets stay refused. New `liveReleaseRefusalsV1` evaluates all nine coordinates and returns the failing ones with observed values: role, selection, build-mode, snapshot-mode, snapshot-marker, repository-root, code-root, source-root, gate. `liveReleaseRefusalTextV1` renders English / German. The unused `liveRootAcceptedV1` is removed.
- `🚪️acceptance/📖️texts/🔣️.json`: new en/de catalog `hub-acceptance`. It has one header message and one message per coordinate, with the same placeholders in both languages.
- `🚪️acceptance/📜️script.ts`: it collects the observed coordinates and throws the bilingual text naming the failing ones.
- `🚪️acceptance/🔣️cases.json` and `🧬️cases.json`: selections are rewritten to the Nx grammar, and a `refusals` section lists the expected failing coordinates (15 rows).
- `🚪️acceptance/🧪️law.ts`: the actual-target test now goes through the Nx child (`createBuildBootstrapCapabilitiesV1`, `projectOwnedNxProcessEnvelopeV1`, `nativeNxChildEnvironmentV1`). The selection and refusal laws use independent SQLite oracles.

## Tests
`bun test ./🌎️hub/🧪️testing/🎛️run/🚪️acceptance/🧪️law.ts`: 5 pass, 0 fail, 158 expects. Sealed with `SEMIO_REPO_SEAL=promote repo test-file` (snapshot ac8f97af0fd2, run 20261214T061708019Z-26309-dvtmtl). The full `os-hub-ts` run was not repeated.
