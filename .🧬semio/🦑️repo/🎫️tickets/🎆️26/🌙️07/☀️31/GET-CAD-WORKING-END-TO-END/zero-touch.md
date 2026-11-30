# Zero-touch provisioning of the cad dev path

Scope: `repo ./📜️script.ts dev playground cad react prototype` and the generic dev path of every plugin. No cargo was run (lane rule), the 6020 server and `.cache/b` were not touched.

## Producers and why they were (not) reached

| Missing here | Owned producer | Reached before? |
|---|---|---|
| `semio-native-transpile` | `@semio-tech/os-plugin-native-transpile-rs:build` | Yes: every `<crate>:component` depends on it; `dev playground` calls `ensureNativeTranspileV1` |
| preview2 shims, shard worker | `@semio-tech/framework-plugin-web:support` | Yes: `prepare-<v>-react-<p>` depends on it; `dev playground` runs `SupportScript` |
| guestslim fonts | `semio-os-infinite:fonts` | Yes: same two paths |
| generated catalog | `@semio-tech/s-dev-composition:generate` via `@semio-tech/plugin-registry:session-<v>` | Yes: hub rows enter the s-dev catalog through `🌎️hub/📇️catalog/🔣️.json` |
| `semio_session.js` | `@semio-tech/s-spatial-kernel-semio-session-rs:wasm` | **No** |
| `cad_geometry.js` | `@semio-tech/s-cad-composition-rs:wasm` | **No** |

Root cause of the two gaps: the cad playground row declared no `engines`. `playgroundPreparationTargets` adds `<engine project>:wasm` to `prepare-*` (hence `activate-*`, `dev-*`) only for the row's `engines` plus `devContribution.browserSessionFactories`; the latter is a closed enum of four framework engines, so cad engines cannot go there. `dev playground` provisioned only catalog-delivered engines, so the gitignored `🕸️bindings` of the two source engines stayed absent and the browser got a silent 404 on the dynamic `import`. The other four were already wired; they were missing here only because the agent used native scripts instead of the repo path (`dev playground` never ran).

## Changes (schema-first, no migration, no compat)

- cad row `engines = [semio-session, s-cad-composition]` in `🌎️hub/🧩️compositions/📐️cad/🧩️component/📦️packages/🦀️rust/Cargo.toml`.
- Engine catalog `…/🕸️engines/📇️catalog.json`: `wasmBaseName` on the two source rows; new `frameworkOsEngineBindingsV1(sourceOwner)` (re-exported in the public entry; `undefined` for catalog-delivered engines).
- New component `…/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️produced-outputs/`: `🔣️.json` + `🧬️schema` (producing target per output), `📖️texts/🔣️.json` (en/de), `🟦️.ts` (refusals as `RepoErrorV1`, `missingFilesV1`, `engineWasmProducerScriptV1`).
- `…/🧑‍💻dev/♻️activation/🧰️preparation/🟦️.ts` (the `prepare` step of every dev/serve/activate lane): missing catalog, vendor shims, shard worker, stale shard worker, fonts and engine bindings refuse with path and `repo run <producing target>` in en and de (codes `missing`/`stale`, rendered in the resolved language).
- `…/🦀️native-transpile/🟦️.ts`: `nativeTranspileBinaryV1` refuses the same way, naming `…native-transpile-rs:build`.
- `…/🎛️commands/🛠️dev/🎮️playground/🟦️.ts`: new `ensurePlaygroundEngines` produces the row's engine bindings through the engine's own `wasm` command (script resolved from its project manifest), re-checks, refuses naming `<project>:wasm`.
- `✏️s/🧑‍💻dev/📐️cad/🏗️build/📜️script.ts`, `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🏗️build/📜️script.ts`: `export class WasmScript` plus main-module guard (importing no longer runs the script).

## Tests (`repo test-file`)

- `🧾️produced-outputs/🧪️tests/🟦️.ts`: 4 of 4 pass (Ajv schema; every producer is a real authored target; en/de refusals name path and target; injected existence check; wasm script of cad, session, puzzle resolves to an existing file, compared with an independent `posix` oracle).
- `⚡️caching/🧪️tests/🎮️playground-engines/` (JSON fixture + schema; runs the real `playgroundPreparationTargets`, `playgroundSessionTargets`, `componentBuildTargets`): 3 of 3 pass. The dev target of a two-engine row reaches session/catalog generate, support, fonts, component, describe, native-transpile and both engine `wasm` targets (walk over generated edges plus real authored `dependsOn`). The real cad row parses identically with Bun.TOML and `@iarna/toml`, names both engines, their projects expose `wasm`, bindings are `semio_session.js`/`cad_geometry.js`, hub catalog contribution covers the manifest. No negative run (fixture without `engines`) was made.
- cad `🎮️playground-registration`: 3 of 3 pass.
- `repo typecheck` of the changed directories: no error in changed files; 2 errors in untouched `🦀️native-transpile/🔗️link/🧪️tests/🟦️.ts`.
- `🌐️vite/📥️artifacts/🧪️tests`: 37 pass, 8 fail. The failures concern files I did not touch (site script inventory, products-root resolver, flow-core optimizer name, ...); not investigated, not claimed fixed.

## Real graph run (honest outcome)

`repo run @semio-tech/framework-os-dev:dev-cad-react-prototype --dry-run --lang=en` (plans only, executes nothing), started 15:40, ended 15:44:58 with exit 75 after about 5 min: "The project graph could not be read": the owner `✏️s/🧑‍💻dev/🚀️entry/🧭️format-catalog/🟦️.ts` cannot load because the generated `…/🤖️generated/stdio-format-claims.json` is absent. That is a further zero-touch gap (a generated input needed at graph-read time; producer `generate-stdio-format-claims`, a dependency of `s-dev-composition:generate`) and blocks the real plan on a clean checkout. Not fixed here; the plan was therefore not obtained and the real-graph reachability is proven only by the fixture test. Log: `🗑️generated/zerotouch-dryrun.log`.

## Open / unverified

- Graph-read-time generated inputs (`stdio-format-claims.json`) must be provisioned before the graph can be read at all; owner to decide (generator prerequisite at bootstrap).
- A catalog generated before the `engines` edit lacks the cad engines; `ensureCatalog` only checks file existence. Regenerate once.
- `ensurePlaygroundEngines` not run end to end (cargo and wasm-bindgen: lane B).
- `koordinator` row (same cad plugin, other shell) declares no engines.
- Windows/Linux not run; paths use `node:path`, texts carry no shell syntax.

# Follow-up (coordinator round 2)

## 1. Graph cannot be read on a clean tree (exit 75): root cause and fix

- Chain: `🌎️hub` cad row `devContribution.browserEntry` is a `runtimeSourceEntries` input of `dev-/serve-cad-react-*`. `playgroundPreparationTargets` hands it to the selected-compile-import walk (`🔎️owner-discovery`, line about `requirePhysicalSourceV1`). The entry imports `🚀️entry/🧭️format-catalog/🟦️.ts`, which imports the gitignored `🤖️generated/stdio-format-claims.json`. A relative import of a generated file is accepted only when a generator contract (`🔣️taxonomy.json` `generatorContracts`) declares an ignored output root for it; then it becomes a producer edge. No contract existed, so the walk demanded the physical file: "Cannot find module", classified as a withheld owner, and the whole `framework-os-dev` owner (every playground target, not only cad) was unserved.
- Producer: `@semio-tech/s-dev-composition:generate-stdio-format-claims` (`✏️s/🧑‍💻dev/📋️project.json`), which `s-dev-composition:generate` already depends on. So it is a missing declaration, not a true cycle: the producer needs no generated input (its script reads authored artifact definitions only).
- Fix: new generator contract `stdio-format-claims` (`taxonomy.json`: owner `✏️s/🧑‍💻dev`, producer target, `preview-stdio-format-claims` (new target, script command `stdio-format-claims preview`), check target, authored input patterns, ignored output root `…/🚀️entry/🧭️format-catalog/🤖️generated`). The import now resolves to the producer edge and the graph reads without the file.
- Tests (pure code, `🕸️graph/📥️inference/🧪️tests/🧬️generated-imports/🟦️.ts`, 2 of 2 pass): the real `readBuildProducedCompileOutputV1` resolves the claims import to `…:generate-stdio-format-claims`; and a law over every tracked dev-layer source: each relative import into a `🤖️generated` directory is either a tracked file or has an owned producer (no other unowned generated import exists today).
- My first contract draft broke `loadCatalogTaxonomy` ("inputPatterns must be unique and lexically ordered"); that was my defect, found by the artifacts suite, fixed (UTF-16 order as the audit sorts).
- Not run: the real `repo run --dry-run` again (a peer-free graph read takes minutes under load); the pure resolution above is the proof.

## 2. The 8 failing artifacts-suite tests (`🌐️vite/📥️artifacts/🧪️tests/🟦️.ts`): now 45 of 45

Each classified by reading the owned code; none was a defect of the product.

| Test | Cause | Evidence | Action |
|---|---|---|---|
| browser inventory, package inventory | environment: `SEMIO_TICKET_DIR` not set in my invocation | error text "Actual ticket fixture sink required" | none (pass with the variable set) |
| Vite callers inventory (2 rows) | stale test: the site bundle moved from `📦️site/📜️script.ts` to `📦️site/🟦️.ts` (play, mit-bestand); play runtime now passes `engines: scope === undefined ? "play" : "renderer"` | grep of both files | fixture paths updated, test accepts the scoped form |
| model product boundary | stale test: `withCompilerWorkspaceWriteV1` was split into `…StageWriteV1` and `…SharedWriteV1`, which `📦️model/🟦️.ts` uses | grep | names updated |
| products-root DATA has no physical owner import | stale test: the resolver now imports the pure `🏠️machine-state` module and the pure schema re-export | both import only `node:path` / JSON | allowed, and the test now asserts that module's own imports |
| Native manifest | stale fixture: schema requires `consumes` per module | Ajv error `missing consumes` | fixture carries `consumes: []` |
| browser codegen capture | stale expectation: the capture passes `budgetMs: 0` plus `deadline: phase` (lease deadline owns the finite budget) | source line | test asserts both |
| engine optimizer names | stale test: it read `📜️script.ts` of the owner, but flow, cad and session producers live in `🏗️build/📜️script.ts` | the three project `wasm` commands | test resolves the script through `engineWasmProducerScriptV1` (all 10 rows verified) |

## 3. Stale catalog and koordinator

- Freshness by content: new `catalogFilesCurrentV1(outDir, files)` (`🔌️plugin/📇️registry/📽️projection/🟦️.ts`): same file set and byte-identical content. `ensureCatalog` in `dev playground` no longer returns on "files exist": it renders the catalog from the declared publication (as `GenerateScript` does, `staleChannel: "exclude"`) and regenerates unless current. The graph route was already content-keyed (`session-<v>` inputs).
- Test (`🧑‍💻dev/🧪️tests/🔁️catalog-freshness/🟦️.ts`, 2 of 2 pass, bun): set/bytes/extra-file/absent-dir cases with an independent SHA-256 oracle; the real render has 2 engines on `cad` and `koordinator`, and a catalog published with those rows emptied is detected as stale and becomes current after republish.
- koordinator: its row now declares the same two engines (the mit-bestand shell packages depend on the cad TS package and the semio kernel, whose dynamic imports need both bindings).
- Cost: superseded by the receipt below (round 3); `ensureCatalog` no longer renders on launch.

# Follow-up (round 3): content-keyed catalog receipt

- Design: `GenerateScript` renders through a recording view (`📇️registry/🧾️catalog-receipt/🟦️.ts`) and writes `🧾️receipt.json` beside the outputs: SHA-256 of every manifest/descriptor read (text/bytes), the raw listing digest of every directory that leads to a read file plus every directory of depth 4 or less, the kind of paths no listing covers, the digest of the generator (registry sources and data, library discovery, taxonomy; tests and generated trees excluded) and the digest of the published outputs. `ensureCatalog` (`dev playground`) calls `catalogReceiptCurrentV1`: replay of those reads, no render; it generates (render, publish, new receipt) only on mismatch or absence. A hand-edited output, a changed generator, a changed manifest or descriptor, an added or removed entry in a recorded directory, or a missing receipt all mismatch.
- Measured (this host, load about 20, 2 runs, real workspace): full render 31 to 41 s (first measurement 27 to 32 s); receipt verification 2.2 to 3.2 s with 31,603 observations (8,509 content reads, 12,613 listings); receipt write 0.4 to 0.7 s; generator digest 13 to 35 ms. A first design replaying every listing of the render's walk (138,844 directories) took 10.7 s, so listings were cut to those leading to read files plus the shallow tree. Verification is roughly 12 to 15 times faster than the render.
- Limit, stated: a new crate added below a deep directory that no manifest was read under and that is deeper than 4 levels is seen only by a full render (the law test), not by the receipt. Regenerate explicitly (`repo run @semio-tech/s-dev-composition:generate`) in that rare case.
- Law test (`🧑‍💻dev/🧪️tests/🔁️catalog-freshness/🟦️.ts`, 3 of 3 pass, 115 s on a worker): renders fully and compares; the receipt holds for the published render and agrees with `catalogFilesCurrentV1`; an edit of the cad manifest (engines line removed) makes the receipt fail and the full comparison fail; a tampered output fails both; restoring it holds again; a deleted receipt fails; verification is faster than the render.
- `repo typecheck` of the receipt module, the test and the playground command: passed.
