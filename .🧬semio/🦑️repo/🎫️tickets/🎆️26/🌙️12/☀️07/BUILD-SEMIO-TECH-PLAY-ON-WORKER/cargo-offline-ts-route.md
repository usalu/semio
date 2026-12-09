# TypeScript Cargo route: network grant is the grant, never the child's `--offline`

## Change

The TS route now has the native semantics of `cargo-offline-registry-gap.md`:

- `cargoDependencyFetchArgumentsV1(manifest, network)` (the `args` parameter is gone): the fetch gets `--offline` only from the closed network grant (`network.offline`, which the caller derives from `CARGO_NET_OFFLINE`). `--offline` or `--frozen` on the child no longer turn the fetch offline. The fetch environment carries `CARGO_NET_OFFLINE` from the grant, not from `args.includes("--offline")`.
- `ensureCargoRegistryV1` (new, in the shared lock module) is the TS twin of native `ensure_registry`: it reads `Cargo.lock` of the workspace owning the manifest, checks archive (`registry/cache/*/name-version.crate`) and index entry (`registry/index/*/.cache/...`) per locked registry package, and when something is missing runs `cargo fetch --locked --manifest-path` under a per-home try-lease (`cargo-lock:registry:<home>`), with the progress lines `fetching`, `waitingRegistry`, `fetched`, the refusals `unfetchableOffline` (grant absent, no fetch) and `unfetchable` (fetch failed or left a gap, crate named by Cargo), and cancellation (`status null` becomes an `interrupted` refusal). It never writes `Cargo.lock`.
- Policy and messages come from the one lock schema (`registryCache`, `registryIndex`, `archiveSuffix`, `resourcePrefix`, `pollMilliseconds`, `waitingReportMilliseconds`, `fetching`, `fetched`, ...). `ensureCargoLockV1` shares its refusal builder with the new function.
- `ensureRepositoryCargoRegistryV1` (new, repository port: `acquireResourceLease` try-lease, `captureOwnedCommandResultV1`, control cancellation, stderr progress) and `ensureRepositoryCargoLockV1` now takes the offline flag from `CARGO_NET_OFFLINE=true` alone (it used to OR in `--offline`/`--frozen` of the child, the same conflation as native `ensure_lock`).
- `ensureRepositoryCargoLocksV1` (before the locked fetch, outside the exclusive ready lease, like native `ensure_lock`): per distinct manifest it settles the lock (not for snapshot sources), then, when the child is offline (grant, `--offline` or `--frozen`), ensures the registry. A missing locked crate is therefore fetched online when there is no grant, and refused with the typed bilingual `unfetchableOffline` when there is one.

## Files changed

- `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🟦️.ts` (new `cargoLockedArchivesV1`, `cargoRegistryMissingV1`, `ensureCargoRegistryV1`, `CargoRegistryRequestV1`, shared `cargoLockRefusalV1`)
- `🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🟦️.ts` (re-exports)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🔒️lock/🟦️.ts` (`ensureRepositoryCargoRegistryV1`, offline flag by grant only)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📥️dependencies/🟦️.ts` (fetch arguments, environment, `ensureRepositoryCargoLocksV1`)
- Tests: `🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧪️tests/🟦️.ts`, `📥️dependencies/🧪️tests/🟦️.ts`, `📥️dependencies/🧪️tests/🧫️fixtures/🔣️.json`, `📥️dependencies/🧪️tests/🔒️fetch-order/🟦️.ts`, `🧪️testing/📦️executable/🧪️tests/🌿️runtime-selection/🟦️.ts`
- No schema change was needed: both lock schema copies already carry the registry policy and messages.

## Tests

- New in the lock tests: "the TypeScript registry route equals the language-agnostic vectors the native route is tested with". It reads the native vectors `🛤️native/🔒️lock/📥️registry/🧪️tests/🧫️fixtures/🔣️.json` and asserts: locked archives equal the vectors and a regex oracle; the gap of every scratch home equals the vectors; all seven scripted `ensure` rows (exact Cargo calls, bilingual report lines in both languages, `Cargo.lock` bytes unchanged, fetched count, refusal crate and markers, cancellation); and that both copies of the lock schema (`Policy`, `Messages`) are equal. The native Rust test drives the same file, so neither route can drift without one failing.
- Updated: fetch-argument fixture and test (grant decides, child argument is not an input; the former case "grant false, child `--offline`" now yields no `--offline`), runtime-selection call site.
- New in fetch-order: "the registry is ensured before an offline child and its network grant is the grant alone" (offline child, frozen child, online child, granted).

Run with `repo test-file`:
- `🔒️lock/🧪️tests/🟦️.ts`: 16 pass, 0 fail.
- `📥️dependencies/🧪️tests/🟦️.ts` (aggregate incl. fetch-order, consumption): 20 pass, 4 fail. The 4 failures are extracted-function tests that cannot find other agents' moved code or bindings (`buildRepositoryWasmWebV1` in `🕸️wasm/🔣️policy`, `readNativeCallerAuthorityV1`, `repositoryCargoManifestArgumentsV1` not bound) and do not touch the changed functions.
- `🧪️testing/📦️executable/🧪️tests/🌿️runtime-selection/🟦️.ts`: 1 pass, 1 fail with `machinePathV1 is not defined` inside `runRepositoryCargoTestExecutableV1` (an unbound import of the extracted runner, unrelated to the fetch arguments).

## Promotion

`SEMIO_REPO_SEAL=promote repo test-file --dry-run 🔒️lock/🧪️tests/🟦️.ts` (suite `process:cargo-workspace`, budget 300 s) printed only the route line and no promoted id on stdout or in the run log.
