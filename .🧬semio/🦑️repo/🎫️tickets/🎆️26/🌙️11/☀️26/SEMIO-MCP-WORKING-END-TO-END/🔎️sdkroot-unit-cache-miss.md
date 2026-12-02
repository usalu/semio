# SDKROOT and the unit-cache miss (run wtq0lJL)

## Evidence
- `report.md` of `wtq0lJL`: 74 explained misses, 55 differ in `env:SDKROOT`; the rest differ in `cargo`, `platform`, `toolchain`. The `extern:*` entries are cascades (a dependency re-keyed, so every dependent re-keys). Seven earlier component runs show no `env:SDKROOT` at all, so only this launch (Claude Code, then MCP launcher, then child `repo run`) carried a different SDKROOT.
- Key: `keyEnvironmentV1` (`unit-cache/🔏️key/🟦️.ts`) adds a row `SDKROOT=⟨sdk⟩<canonical name>` (`sdkIdentityV1`, already path-neutral). An unset SDKROOT adds no row, so set and unset are different keys even when they name the same SDK.
- Launch normalization (`launcher/🍎️sdk-environment`) only stripped an SDKROOT that matched the versionless path regex `.../SDKs/MacOSX.sdk`, and only in `repo cargo` (launcher line 215). This host has `MacOSX.sdk`, `MacOSX27.sdk` -> `MacOSX27.2.sdk`; a versioned link or real directory of the very default SDK (the xcrun shim of `/usr/bin/python3`, an inherited Xcode value) kept a row, and any build path that does not pass through the launcher (the wrapper reads the raw environment) was never normalized.
- Not provable from artifacts: the exact SDKROOT value of that run (the manifests did not record it). Now recorded, see below.

## Root cause
The key treated "unset" and "set to the default SDK under another spelling" as different SDKs; normalization existed only for one spelling at one entry point.

## Fix (one canonical resolution, maximum reuse, no hermetic loss)
- `sdk-environment/🟦️.ts`: new `defaultSdkRealPathV1` (DEVELOPER_DIR, else the xcode-select link, else policy directories; file system only, no process). `normalizeCargoLaunchEnvironmentV1` now also drops an SDKROOT whose real path is the default SDK, plus the shim's injected CPATH/LIBRARY_PATH/MANPATH. A different SDK version stays keyed. Policy and schema gained `developerDirectories`, `sdkDirectories`, `selectionLink`.
- The same normalization is applied where keys are made, independent of how the process was launched: the rustc wrapper (`unit-cache/📜️script.ts`, `inputsOf`) and the build-script run key (`unit-cache/🏗️buildscript/🟦️.ts`).
- `SDKROOT` joins `VALUE_ENVIRONMENT` in the key module so manifests record its value and the next `nearest ... differs in env:SDKROOT` can be explained by value.
- Trade-off: an in-place change of the host default SDK without a new SDK name is not seen (as before for the launcher path). Keying the default's identity always would be stricter but retires every cache entry once (about 45 min per host).

## Tests
- `launcher/🍎️sdk-environment/🧪️tests/🟦️.ts` with language-agnostic rows in `🧫️fixtures/🔣️.json` (layout of directories and links under a temporary developer directory): versioned link to default, real directory of default, other SDK by link, other real SDK, unknown SDK.
- Run with `repo test-file`: sdk-environment 2 pass; unit-cache portable 43 pass; key 10 pass; churn 9 pass. `unit-cache/🧪️tests/🟦️.ts` was skipped (needs host headroom). No cargo or component build was started.
- Limit: the pre-existing Python key oracle covers `keyEnvironmentV1`, which is unchanged; the normalization is pure fixture-driven TypeScript.
