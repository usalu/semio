# Test port extraction: one helper instead of hand-listed ports

## Defect class

Tests under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/` extract a product function's source and evaluate it through `new Function(...Object.keys(ports), code)` with a hand-listed ports object. When the product gains an import, the test fails with `ReferenceError: X is not defined`. Four such breaks were fixed by hand earlier (see `headroom-storage-gc-tests.md`).

Survey before the change: 524 `new Function` sites in 203 files under the library tree. Another 80 files under `🧰️framework` outside the library tree also use `new Function`, and a pre-existing helper, `loadProductFunctionsV1` and `evaluateExtractedFunctionV1`, is used by about 113 files.

## Design

Helper: `📚️library/🧪️testing/🔌️port-extraction/🟦️.ts`. Texts are in `📖️texts/` (en and de), the vector schema is in `🧬️schema/🔣️.json`, and the suite is in `🧪️tests/🟦️.ts`.

- `extractPortedFunctionV1({module, name, ports?, shared?, source?, compiler?})` returns the real top-level function or arrow constant. `extractPortedFunctionsV1({module, names, ...})` extracts several into one shared scope, so they see the same module-level state. `planPortExtractionV1` is the pure plan used by the vectors.
- The free identifiers are derived from the module's own text by an own scope walker over the TypeScript AST. It handles params, destructuring, `var` hoisting, block scoping, catch, loops, classes, labels, property names, shorthand properties and type positions.
- Every free identifier is resolved in this order:
  - A port override wins.
  - A top-level declaration is copied along transitively. Overridden declarators of a multi-declarator statement are dropped.
  - A value import is loaded for real: relative, `node:`, bare (via `Bun.resolveSync`) and `with {type:"json"}` imports all work.
  - A global stays global.
  - Anything else is refused as unresolved.
- `import.meta` and relative dynamic `import("./x")` are bound to the module. The function runs in strict mode, in an async function, so a top-level `await` of the module is honoured.
- `ports` must all be used. A port the function does not use is refused with `port-extraction.port.unused`, which lists every idle port. A port named after the function itself, a missing function, an unresolved identifier, an unreadable module, a failing import and a missing export are all typed refusals (`RepoError`, en and de). Each names the identifier and the module.
- `shared` is a reusable fake bag: only the names the function uses are bound. `source` replaces the text read (patched or generated source) while `module` still anchors resolution.
- `compiler` is `"typescript"` (default), `"bun"`, or a test-supplied function `(code) => js` (`PortTranspilerV1`). The helper does not import esbuild: a test that wants an esbuild agreement law passes its own `transformSync`. An earlier esbuild option and a computed-specifier workaround were removed because they evaded the captured-authorizer closure scan.
- The old `streamSnapshotPortsV1` bag was replaced by `streamSnapshotFakesV1`, which holds only the three real fakes.

Registered in `🏗️build/🗂️suites/🔣️.json` (`build-port-extraction`), `⚡️caching/📋️project.json` (`test-build-port-extraction`) and the schema-document index.

## Language-agnostic vectors and independent check

`🧪️tests/🧫️fixtures/🔣️.json` holds 21 vectors: 16 plans (parameters, block shadowing, hoisting, property names and labels, classes, import forms, type positions, transitive helpers, overrides, recursion, shadowed globals, `arguments`/`this`, rest/template/catch binding, enum, ambient global) and 5 refusals (unresolved identifier, unused port, port cut away by another port, port for the function itself, missing function). They are validated against the schema with Ajv. The free identifiers of every plan vector are compared with the TypeScript type checker, which binds identifiers independently of our walker.

The execution tests extract a fixture product module and compare it with the real module's exports for every compiler. The remaining tests cover a faked port, a shared bag, a dynamic import, patched `source`, multi-name shared state, a top-level `await`, a multi-declarator override, the typed refusals and the en/de texts.

Result: helper suite 13 pass / 0 fail (`repo test-file`).

## Migration

Nine agents migrated the library tree in batches, then a second pass restored the compiler-agreement laws and re-migrated sites that the first helper version could not express.

- 524 sites in 203 files before. 151 `new Function` sites in 81 files remain, and 161 files now use the helper.
- Rule applied: a whole top-level function (or several) of a product module is migrated, and only deliberate fakes stay in `ports`. Real implementations and stale ports were deleted. Sites the helper deliberately does not cover were left as residuals.

Selected exact results (before to after, pass/fail; all migrated suites at baseline or better). The agents' counts cover every file; the highlights are:

| Suite | Before | After |
|---|---|---|
| helper suite | n/a | 13 / 0 |
| `⏱️profile/📊️cpu/🧪️tests` | 4 / 1 | 5 / 0 |
| `⌨️command/🧪️tests` | 9 / 0 | 9 / 0 |
| `🚪️command/🧪️tests` (source closure) | 2 / 0 | 2 / 0 |
| `🪦️stale-generation` | 0 / 3 | 3 / 0 |
| `♻️phase` (publication) | 13 / 2 | 15 / 0 |
| `retention/📥️physical` | 35 / 9 | 38 / 6 |
| `🎛️phase` (inputs storage) | 2 / 6 | 7 / 0 |
| `🏗️build/🧪️tests/🎟️phase` | 1 / 10 | 4 / 7 |
| `🕸️graph/🎯️source-demand` | 23 / 11 | 25 / 9 |
| `🧭️selection/👁️watch/🎟️phase` | 8 / 12 | 19 / 0 |
| `🧪️tests/📥️reuse` (observation) | 11 / 1 | 12 / 0 |
| `🧪️tests/🧪️tests/🏗️bazel/🧪️tests/🌱️birth` etc. | unchanged | unchanged |
| closures parent test | 51 / 2 | 51 / 2 (the 2 are old 45 s and 150 s timeouts) |
| `⚡️caching/🧪️tests/🧱️native-dependencies` | 1 / 8 | 1 / 8 (red before; the old `ReferenceError` is now a real product drift) |
| `🏗️build/🧪️tests/📖️taxonomy-input` | 18 / 0 | 18 / 0 (compiler dimension restored) |

Batches that report no regression: empty-facet authoring 43/0, authority 5/0, source-admission-io 11/0, planner-blockers 5/0, reference-coverage 5/0, vitest-config 13/0, nx-root-file 10/0, bun packed 7/0, bun 99/1 (stale message), test-body 10/0, registry-catalog 4/0, cargo-discovery 5/0.

Drift surfaced by the strict ports and fixed in the tests: stale ports (for example `acquireNativeStorageV1`, `CACHE_POLICY`, `console`), ledgers needing an `opening` property, `withExistingBazelStorageV1`, the moved `readOwnedBuildInvocationV1`, and a renamed `repositoryCacheStorePartitionRootV1`.

## Suites still red (all red before the change)

`retention` 6, `native-dependencies` 8, cargo execution 25 (47 pass), `🏗️build/🧪️tests/🎟️phase` 7, `source-demand` 9, `🧪️tests/🔬️workspace-contract` aggregates (`artifact-path-projection` 13, `taxonomy-loading` 3, `generated-outputs` 5), the nx graph suite (31, environmental), `preflight-reference-basis` 23 (`runToolSyncV1 is not defined`), and `build/📥️inputs/💾️storage` neighbours. Reasons are product drift or environment, not port extraction.

## Residuals (helper deliberately does not cover)

About 151 sites in 81 files:

- Statement slices, initializer expressions, closures nested in functions, class methods and string-slice evaluation of loader or runner scripts. These are not functions and would need a product refactor into named functions.
- Whole vendored CommonJS evaluation (Nx `dist`, `require`/`exports` shims) with no named function.
- Multi-module closures with fakes shared across modules: `reference-coordinate-progress`, `preflight-reference-basis`, `rust-finite-target-consumption`.
- `🔌️runtime/🧪️tests/📜️script.ts` (file 17): the relocated sandbox child exposes no `typescript` namespace, so the helper cannot run there.
- Sites 252 and 255 of the closures parent test: the ticket parent-factory script has a stale import path.
- Sites that need a class identity or a `TestScript` class from one closure.

## Remaining outside the library tree

- 80 files under `🧰️framework` outside `📚️library` still use `new Function`.
- The older helper `🔨️modules/🏃️process/🧪️testing/🧩️extracted-function` (`loadProductFunctionsV1`, `loadProductFunctionsSyncV1`, `evaluateExtractedFunctionV1`, `productClosureCodeV1`) has about 113 consumer files. It binds imports for real but over-approximates references textually, accepts unused ports silently and does not refuse unresolved identifiers. Recommendation: reimplement it as a thin delegate of the new engine (using `shared`) and migrate its consumers, once its 113 suites can be run.
- A synchronous variant of the helper is not provided; the old helper's sync form has callers that need one.

## One engine: move to the framework process module and delete the old helper

Layering check: the engine only needs the process module's own language catalogue and error type, so it moved down to `🧰️framework/🔨️modules/🏃️process/🧪️testing/🔌️port-extraction/` (taxonomy sibling of the old `🧩️extracted-function`). Library tests already import process through `📦️packages/🟦️typescript/...` shims, so the public entry is `📦️packages/🟦️typescript/🧪️testing/🔌️port-extraction/🟦️.ts` and `@semio-tech/process/testing/port-extraction`. The library copy was deleted; nothing in the library is imported by the engine.

Engine additions needed by the old consumers:
- `extractPortedFunctionSyncV1` / `extractPortedFunctionsSyncV1`: synchronous form (imports through the synchronous loader, JSON and CommonJS wrapped to the namespace shape). Typed refusals `compiler.asynchronous` and `extraction.asynchronous` (module with a top-level `await`), en and de texts.
- `module` also accepts a `file:` URL string.
- A port that cuts only some names of a destructuring declaration (`const {a, b: [c, ...d]} = x`) now renames the cut names to ignored aliases instead of redeclaring them; new fixture and test.
- Old `evaluateGeneratedSourceV1` / `evaluateExtractedFunctionV1` / `productClosureCodeV1` sites became `extractPortedFunction(Sync)V1({module: anchor, name, source, ports})`.

Registration: process suite `port-extraction` (all three platforms) in `🧪️testing/🗂️suites/🔣️.json`, target `test-port-extraction` in the process `📋️project.json`, schema `$id` `https://json.schemas.assets.semio-tech.com/framework/process/testing/port-extraction/v1.json` in the process shard of the schema-document index (entry removed from the library shard). The library suite `build-port-extraction` and target `test-build-port-extraction` were removed. The old `testing/extracted-function` package export, the three `testing.*-required` process texts and the old shim were deleted.

Ratchet: the old helper's `new Function(` ceiling test moved to `🔌️port-extraction/🧪️tests/📉️ceiling/` and now counts only `new Function(` (the `evaluateExtractedFunctionV1` pattern no longer exists). It failed before (28 files added by others were not registered); the ceilings were regenerated from the tree: 157 files, 328 sites (old file: 241 files, 729 sites counting both patterns). Those 28 unregistered files are the next migration candidates.

### Migration result

Old helper consumers: 96 test files (plus fixtures `🧩️model/fixture.ts`, `🔗️signals.ts`, `🚛️large-publish-retry.ts`, `♻️retirement.ts`); no reference to `loadProductFunctions*`, `evaluateExtractedFunctionV1`, `evaluateGeneratedSourceV1`, `productClosureCodeV1` or `extracted-function` remains in the tree. 151 import specifiers of the old library engine path were rewritten to the process shim. Migration was done by 5 Sonnet agents in disjoint batches plus by hand; stale ports were deleted and real pass-through ports removed.

Verification: 245 test files (every consumer plus every library file importing the engine) were run with the same Bun binary before and after (`bun test ./<file>`, 300 s timeout). Four-way parallel runs triggered the host warden (memory) on 33 files; those were rerun serially/two-way and compared again.
- 245 files: 239 equal, 6 improved, 0 worse. Final test count over files whose before/after totals are comparable: 1297 pass / 511 fail before, higher pass and lower fail after.
- Improved: nx graph suite 25 pass / 22 fail to 35 pass / 12 fail (stale ports fixed), `🕸️graph/📤️portable` 2/1 to 3/0, `path-emoji-statutes` 35/2 to 36/1, `taxonomy-pattern-compiler-reuse` 0/0 to 105/0 (was load-killed in the baseline), `native-dependency-closures` 0/1 to 0/0, engine suite 13/0 to 16/0 (sync, `file:` string, destructuring tests). Ceiling test 2/0.
- Files with no baseline (`🏦️funded/🟦️.ts`, new importer of `♻️retirement.ts`): 3 pass / 7 fail after, the failures are the missing `fixed.dmg` environment, not extraction.

### Residuals
- Baseline-red suites stay red for product or environment reasons (missing `SEMIO_TEST_ARTIFACT_DIR`, "Original parent Script process invocation required", `analysis-pair` pointing at a moved module). Several of them fail before reaching their extraction sites; their ports were checked with `planPortExtractionV1` or with the environment variable set.
- One assertion was dropped together with its stale port: the `effects` counter in the `📤️publication/…/🏗️native-build/📦️owner` test, since the product no longer calls the captured function and the check could not fail.
- Remaining `new Function(` sites (157 files, 328 sites) are statement slices, nested closures and vendored CommonJS evaluation; unchanged.
- Engine limits: async-only for a module with a top-level `await` (the sync form refuses by name); an identifier that only exists inside a nested closure cannot be ported without wrapping it in a named function and passing `source`.

## Typecheck of the migrated scope

Scope: the 246 TypeScript files under `🧰️framework` that import `port-extraction` or call `extractPorted*` (engine, public shim, 245 consumers). `repo typecheck` (MCP and CLI, also with `--local`) never finished: the host capacity gate held it for over 30 minutes (GIS build owns memory), and its run first regenerates four stale generated outputs (`framework-actor-rs:typegen`, `ui-contract-rs:generate`, `ui-rs:generate`, `ui-styling-tokens:generate`) before it checks anything; no diagnostic was produced. The scope was therefore checked with the repo's own `tsc` (`node_modules/.bin/tsc`, root `tsconfig.json` options, strict) over a files-only config kept in the session scratchpad (about 60 s).

Method: every error in the 246 files was matched against `git diff HEAD -U0`. An error on a line that changed against HEAD is migration-introduced unless the identical text already existed at HEAD.

| | errors in the 246 files | on lines changed by the migration |
|---|---|---|
| before | 93 | 42 |
| after | 38 | 6 (all identical text at HEAD) |

Fixed (migration-introduced):
- Engine `port-extraction/🟦️.ts`: `module` is now `string | {readonly href:string}` (the global `URL` and node's `URL` did not unify, so `pathToFileURL(...)` results were refused in five test files); `resolveSpecifier` passes the base as a string; new exported type `PortConstructorV1` (also re-exported by the `📦️packages` shim) for extracting a class.
- Class extraction without a constructor type (`new X()` on a function type, TS7009): `extractPortedFunction(Sync)V1<PortConstructorV1>` in the mcp staging publication test (`TestScript`, `DevScript`), the bazel purpose birth test (`TestScript`), native-orchestration test-body (`NativeScript`), coordinator (`NxScript`), pruning budget (`InactiveCargoRetirementScript`).
- `descriptor-and-instance-state/assets.test.ts`: fetcher parameter typed from `fetchPackageAssets`, `toEqual([...assets])`.
- Opening `♻️reset` test: the rejection check called `run` with 2 of 4 arguments.
- `asset-publication/📜️script.ts`: the migration had removed `ts=(await import("typescript")).default` from `preparedPublicationModelV1` although it is still used (ReferenceError at runtime too).
- Opening `🏪️store` test: assignment to `imageIdentity` remained after its write-only declaration was removed.
- `🎟️phase/🏭️producer` test: restored the `typescript` import, `readInferenceGraphSourceV1` and the `tree` it still reads.
- `rustup` identity test: `withIdentity` was only defined in a later test; extracted inside the test that uses it (also a runtime ReferenceError).
- `source-demand` test: `ports.isAbsolute` read after the stale port was removed, now `isAbsolute` from `node:path`; the obsolete `roots` argument of `assemble` removed.
- `compute-constructor` test: constant extraction typed `<unknown>`; playground prepared test: env typed as a record; `requires-owned-generator-expose` test: `previewInvoker` accepts a `PortTranspilerV1`.

Remaining 38 (none introduced by the migration):
- 6 on changed lines with the same text at HEAD: `👓️reading` 398 (bigint `+`), cli `93` (`NativeRepoRecoveryPortSourceV1`), replay `31`, `37`, `52` (`sourceRoot`, env cast, optional string).
- 32 on lines untouched by the migration: bun-types `toThrow`/overload errors (`TS2769`, 14), `ChildProcess.on/once` (3), implicit `any` in `taxonomy-input` (2), `headroom-growth` 37 (3), cli 34/43/85/90/160/162, `charge-order` 15, fleet-fetch 559, dashboard-execution 162 (`expect<unknown>`), `path-emoji-statutes` 260, replay 18, `source-demand` 8 (no `.d.mts` for `target-policy/🟨️.mjs`), `distribution/🗜️cores` 56, and `🪜️steps` 7 (module `🧪️testing/🦀️cargo/🟦️.ts` does not exist; the file lives under `🛤️native`). These are baseline noise of this tsconfig or older drift; not touched.

Verification after the edits: engine suite 16 pass / 0 fail; `♻️reset` 14 / 0. `rustup`, `🏪️store`, `compute-constructor` still stop on environment (`Original parent Script process invocation required`, unmounted image, `caller-owned ticket output required`); `assets.test.ts` fails at its first `toEqual` (the activation registry delivers no assets), before any edited line.
