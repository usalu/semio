# Authenticated CAD scenario preflight audit (read-only, 2026-12-15)

Scope: `HUB_CAD_ROOT_E2E=1 SEMIO_SOURCE_SNAPSHOT_MODE=off SEMIO_LANGUAGE=en repo run os-hub-ts:test-authenticated-cad --configuration=release`.
Code read only. Nothing was run. Paths abbreviated: `HUB` = `🌎️hub`, `SC` = `HUB/🧪️tests/🤝️two-client-document/📐️cad-authenticated-root/🏃️scenario.ts`, `LB` = `HUB/🚀️local-bootstrap/🏃️execution/🟦️.ts`, `PUB` = `HUB/🏗️bootstrap/🧾️provenance`.

## Route resolved for this invocation

- The Nx child carries `selection = nx run os-hub-ts:test-authenticated-cad --configuration=release [--parallel=N]` (see `hub-cad-gate.md`).
- `hubCadSourceScopeV1` (`HUB/🧪️testing/🎛️run/📏️budget/🟦️.ts:15`) requires the prefix `repo run os-hub-ts:two-client-e2e`, so the scope is `live`.
- `hubCadRetainedBudgetsV1` returns `undefined`, so the scenario budget is `cad.testMilliseconds` = 28,800,000 ms (8 h). The acceptance phase is 29,700,000 ms. Both are finite and generous.
- `runHubVitestV1` (`HUB/🧪️testing/🎛️run/🟦️.ts:21`) takes the `owned` route, which runs `runAuthenticatedCadRootV1` in-process under Bun.
  - It never builds the vitest `environment` object that deletes `OS_HUB_BINARY`, `HUB_E2E_*` and the like. The scenario reads only `process.env`.
  - The only env var it reads is `SEMIO_HUB_CAD_RETAINED_DIGEST`. It must be unset; with scope `live` any value throws (`📸️retained/🟦️.ts`).
  - `HUB_E2E` and `HUB_E2E_BACKEND` are not needed.
- Marker: `completeOwnedCadRootV1` (`🧾️completion/🟦️.ts`) writes `CAD_ROOT_COMPLETION_MARKER_V1 + "\n"` to stdout only after `run()` resolves.
  - That is the only path, and it is correct.
  - The owned route never calls `requireCadRootCompletionCountV1`. The count check is vitest-route only. The self-check on the single line is sufficient.
- Language: the scenario has no language handling. `SEMIO_LANGUAGE` only affects error texts. The gate texts (`🚪️acceptance/📖️texts`) render en and de, so en and de both work.
- Backend: `isolatedBackend:"sqlite"` strips `OS_HUB_STORAGE_*`, `OS_HUB_DIRECTORY_*`, `OS_HUB_DATA` and `OS_HUB_ADMIN_DIR` from the Host environment, then forces sqlite (`🚀️local-bootstrap/🎛️host/🟦️.ts:12`).
  - `credential set` gets `OS_HUB_DATA` plus sqlite explicitly (`SC:50`), the same as the working two-client scenario.
  - Passwords of 26 characters and the fixture emails are valid.
- Fixture path: `new URL("../../🧫️fixtures/📐️cad-mutation-envelopes-v1/🔣️.json")` resolves, parses, has 4 envelopes and a closed hash chain. All 15 relative imports in the scenario resolve byte-exactly.

## Findings, ranked by likelihood of failing the run

### 1. CERTAIN: the release `semio-native-transpile` binary is not published
- Evidence:
  - `.cache/b/p/m/browser/release/tools/` holds only `descriptor-emitter`.
  - `semio-native-transpile` exists only under `browser/prototype/tools/native-transpile/darwin/`.
  - The live (non-retained) catalog path calls `transpilePluginComponentAsync` with no `environment` (`PUB/🗃️bootstrap-bundle/🟦️.ts:271`).
    - That reaches `nativeTranspileBinaryV1(repoRoot,"release",process.env)` (`🧰️framework/.../🏗️materialization/🟦️.ts:61` and `🦀️native-transpile/🟦️.ts:44-47`).
    - The binary is missing, so it throws `missingProducedOutputV1("native-transpile", …)` unless `SEMIO_NATIVE_TRANSPILE_BIN` is set.
  - Nothing in the live path calls `ensureNativeTranspileV1`. Only the retained path does, via `withRetainedNativeTranspileV1` (`PUB/🗃️bootstrap-bundle/🟦️.ts:324`).
  - `HUB/📦️packages/🟦️typescript/📋️project.json:23` `test-authenticated-cad` depends only on `semio-os-infinite:fonts`.
  - Earlier runs never got this far. The descriptor emitter was published at 14:22 and the transpile comes after it, in plugin-module materialization, which is after the 3,234 s component build.
- Fix, in order of safety:
  - (a) Before the run: `repo run @semio-tech/os-plugin-native-transpile-rs:build --configuration=release`. It outputs `…/tools/native-transpile/darwin/semio-native-transpile`.
  - (b) Permanently: add `"@semio-tech/os-plugin-native-transpile-rs:build"` to that target's `dependsOn`, as `🧑‍💻dev/…/📋️project.json:271` does. The sealed-selection staleness fix is promoted, but a fresh graph is still needed.
  - (c) Alternatively, call `ensureNativeTranspileV1` in `withMaterializedTrustedCatalogStrategyV1` for the non-retained path.

### 2. HIGH, verify first: the admin SPA dist is probably missing, so `/readyz` never turns ready
- Evidence:
  - `localHubReadinessAdmitted` (`LB:553`) requires `adminAssets.ready === true`.
  - The hub computes it as `admin_dir.is_dir()` (`HUB/🏗️bootstrap/🦀️.rs:196,259`).
    - `admin_dir` is `OS_HUB_ADMIN_DIR`, else the compile-time `CARGO_MANIFEST_DIR/../../🔨️modules/🛡️admin/📦️packages/🟦️typescript/📤️dist`.
  - That directory does not exist in the tree, and no `📤️dist` exists under `.cache`. It is gitignored (`.gitignore:15`), so a checkout snapshot cannot contain it.
  - The isolated sqlite environment deletes `OS_HUB_ADMIN_DIR`, and `startLocalHub` never sets it (`LB:526`).
  - The Host would therefore report `adminAssets=admin-spa-dist-missing-run-os-hub-admin-build` until the 300 s stall bound expires.
  - I could not find a creator of that directory. Dependency tasks of the target do not include `os-hub-admin:build`.
  - Possible counter-evidence: the io-matrix and two-client scenarios use the same readiness call. I did not confirm that they ever passed after the `📤️dist` move, so check this first.
- Fix: in `startLocalHub` (`LB:525`), for runs with no admin dir, create `join(scope.facts.dataRoot,"admin-dist")` and set `env.OS_HUB_ADMIN_DIR` to it, after the isolated-env strip. Only `is_dir()` is needed and the scenario never serves `/admin`. Or add `os-hub-admin:build` to `dependsOn` and make the snapshot carry its output.

### 3. HIGH, environmental: live-origin drift during the hours-long Hub and CAD build
- Evidence:
  - `snapshotSources:true` with `sourceRoot===workspace` takes `withCheckoutSnapshotV1` plus the live-origin watcher (`LB:487-509`).
  - Any edit by another agent or replica to a compiled workspace crate, or to `Cargo.lock`, cancels the build and restarts the snapshot. Four attempts are allowed.
  - Precedent: `authenticated-cad-live-origin-mismatch.md`. An edit to `🧰️framework/.../🎮️mutation/🦀️.rs` and an edit to `🌎️hub/Cargo.lock` each cost a 3,000 s build.
  - The worktree is shared and replicated.
- Fix: freeze edits to `.rs`, `Cargo.toml` and `Cargo.lock` under `🌎️hub` and `🧰️framework` for the duration. TS and md edits are safe unless they sit in the watched closure.

### 4. MEDIUM: timeouts that are tight on a memory-saturated host
- Evidence:
  - `waitFrame` default 15 s: `🧰️scenario-harness/🟦️.ts` (`ms = 15000`).
  - `openSocket` waits up to 10 s for the socket to open (200×50 ms) plus 15 s for Welcome.
  - Per-envelope Ack waits are 15 s (`SC:170,176`).
  - Socket-close waits are 15 s (`SC:157,171`).
  - `fetchTimed` is 30 s per request, including `open-plan`, which verifies receipts and loads the CAD descriptor, and `POST artifact-creations`.
  - First-time CAD wasm instantiation on session open happens inside those 15 s.
  - Readiness uses a progress-based 300 s stall bound (`LB:46`). It resets whenever hub output bytes change, which is acceptable.
- Fix: raise the `ms` arguments in `SC` to 120_000 for Session, Ack and Commands. Raise the Welcome admit to 60_000 and `fetchTimed` for `open-plan`, `socket-grants` and creation POST to 120_000. This does not weaken any assertion.

### 5. MEDIUM-LOW: frame retention cap
- Evidence: the harness keeps at most 64 frames and splices to the newest 32 (`🧰️scenario-harness/🟦️.ts` near the `message` listener).
  - `SC:182-184` rebuilds `observed` from `rejoined.frames` after waiting for the last Commands frame. A heartbeat flood could evict early Commands and make `cadEventsConvergedV1` false.
  - With 4 envelopes arriving as one catch-up burst, this is unlikely but possible on a slow host.
- Fix: exempt `Commands` and `Session` frames from the splice, or collect command mutation ids in a separate array on the holder.

### 6. UNVERIFIED: whether the Hub accepts the CAD fixture bytes (first real run)
- Evidence:
  - The Hub is a schema-agnostic relay. `cad.cad.operation` appears nowhere in hub Rust.
  - The Rust convergence law (`HUB/🧪️tests/🔬️bin-unit/🧭️open-plan/🔬️unit/📐️cad-convergence-laws/🦀️.rs`) uses `sample_envelope`, not the CAD fixture bytes.
  - Acceptance of fixture envelope 1 (`createShapeModel`) depends on the hub-created genesis. The fixture `baseSnapshot` has `documentSchema:"cad.cad"` and the editor kind is `s.cad.cad`. The scenario never asserts that `ready.artifactSchema` relates to the fixture.
  - `SC:159-176` asserts only that the Ack `stages` JSON contains `"Accepted"`.
- Fix (diagnostic only): on failure the `catch` prints the last 12,000 characters of hub output. Before the run, confirm in a unit test that the genesis snapshot sha equals `baseSnapshotSha256`.

### 7. LOW: smaller observations
- The sign-in `origin` header is `http://127.0.0.1:6066`. The same value is used by the working two-client harness, so it is fine.
- Creation polling accepts `indeterminate`; the two-client scenario treats it as failure. This is not a contradiction.
- Descriptor target count: the scenario asserts exactly one `editor` open target for `pluginId==="cad"` (`SC:44`). The committed descriptor lists `s.cad.cad@1/*#editor`. The descriptor mtime (Dec 9 17:04) is recent, so re-check there is exactly one editor row and no second one for `3d.cad`.
- `profiles` in the scenario use `allowedClientClasses ["native","mcp"]` and sign in as `clientClass:"browser"`. This is the same as two-client, so it is fine.

## Preconditions checked and present
- Fonts: `.cache/b/p/m/infinite/release/fonts/.semio-artifact.json` (84 B) and `🔤️guestslim-typst-fonts.bin` (8.7 MB), dated Dec 14.
- CAD component models: `.cache/b/p/m/browser/release/component-models/` has 4 entries, plus `wasm-packages/`. The scenario does not read `component-models` directly.
- Release descriptor emitter: `.cache/b/p/m/browser/release/tools/descriptor-emitter/darwin/semio-plugin-describe`, published Dec 15 14:22.
- Preview2 shim: `node_modules/@bytecodealliance/preview2-shim/dist/browser` exists at the repo root. The live path reads it from the root, not from `🌎️hub/node_modules`.
- Hub `node_modules/@semio-tech/*` links for `framework`, `framework-os`, `framework-replication`, `process`, `repo-lib`, `schema-validator-ts` and `s-dev-catalog-ts` exist. The imported symbols are exported (`native-release` exports `requireNativeBuildSchedulerCompatibilityV1`).
- Registry row for `cad` exists (`✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🔌️plugins.json`), with crate `🌎️hub/🧩️compositions/📐️cad/🧩️component/📦️packages/🦀️rust`.

## Tests under `📐️cad-authenticated-root/🧪️tests` versus the scenario
- No contradictions found.
  - `🟦️.ts` covers the pure modules reload, session, creation, exchange and convergence, each with an SQLite oracle.
  - It also checks the fixture hash chain, including `finalSha256 === baseSnapshotSha256`, which the scenario relies on.
  - `retained-selection.test.ts` covers only the private-snapshot digest, which is not used on this route.
- None of them exercises items 1, 2 or 4 above.

## Recommended order
1. Publish the release native-transpile (item 1) before launching.
2. Resolve item 2: check or provide an admin dir.
3. Raise the timeouts in item 4.
4. Quiet the Rust and Cargo trees (item 3).

## Fixes
Only TS and JSON were edited. No `.rs`, Cargo or `project.json` file was touched, and nothing was run besides bun tests.

### Finding 2 (confirmed and fixed)
- Confirmed: `HUB/🏗️bootstrap/🦀️.rs:196,259` makes `/readyz` require `admin_dir.is_dir()`. The default `🌎️hub/🔨️modules/🛡️admin/📦️packages/🟦️typescript/📤️dist` does not exist, and the isolated sqlite environment removes `OS_HUB_ADMIN_DIR`.
- Fix:
  - The schema `🚀️local-bootstrap/🎛️host/🧬️schema/🔣️.json` now declares `AdminAssets` (environment variable, `admin-dist` directory name, default dist path).
  - `🚀️local-bootstrap/🎛️host/🟦️.ts` has the pure `localHubAdminDirectoryV1`, plus `localHubAdminDefaultV1` and `provisionLocalHubAdminDirectoryV1`.
  - `startLocalHub` (`🏃️execution/🟦️.ts`, after the env build) calls the provisioner. It creates an empty `<dataRoot>/admin-dist` and sets `OS_HUB_ADMIN_DIR` only if the caller left it unset and the workspace default dist is absent.
  - The io-matrix and two-client scenarios share `startLocalHub`, so they get the same fix. Previously they would have hit the same readiness stall on a checkout without the dist.
- Tests: `🎛️host/🧪️tests/🟦️admin-assets.ts` with `🔣️admin-assets.json`. 2 pass.
- Caveat: `🎛️host/🧪️tests/🟦️isolated-sqlite.ts` cannot load. It fails on an import of `…🏃️process/…/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧭️generation/🟦️.ts`, which is missing. This is not related to the fix, but the same missing module blocks importing `🏃️execution/🟦️.ts` outside the repo runner. I could only check the new code by the helper tests, not by loading the whole module.

### Findings 4 and 5 (confirmed and fixed)
- New module `🧪️tests/🤝️two-client-document/🧰️scenario-harness/⏱️budgets/`: schema `🔣️.json`, values `🎛️budgets.json`, helpers `🟦️.ts`, and tests under `🧪️tests/` (2 pass, JSON-driven).
- The budgets are:

  | Budget | Value |
  |---|---|
  | frame and Ack waits | 120 s |
  | Welcome | 120 s |
  | socket open | 60 s |
  | socket close | 120 s |
  | `fetchTimed` | 180 s |
  | creation polling deadline | 900 s |

- The harness (`🧰️scenario-harness/🟦️.ts`) and `📐️cad-authenticated-root/🏃️scenario.ts` read these budgets. The hard-coded 15 s, 30 s, 200×50 ms and 300_000 values are gone.
- Frame retention: `retainFramesV1` drops the schema-declared noise kinds (`Presence`, `CreditGrant`, `Preview`) oldest first. It drops other kinds (Commands, Session, Ack, Welcome) only if those alone exceed the cap. The old code spliced the oldest 32 frames of any kind.
- Both scenarios and the two-client scenario share the harness, so the longer budgets apply to all of them.
