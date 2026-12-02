# Vite tsconfig full-reload on the sourcing dev host (2026-11-30)

## Root cause
`server.watch` is `null` in the shared config (`createFrameworkOsDevConfig`), so Vite runs no watcher of its own. The `semio-source-watch` plugin
(`🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🔖️source-freshness/🟦️.ts`) replaces it with recursive `node:fs` watches over EVERY
top-level repository directory and replayed every event (tickets, other variants, cad, other products) on Vite's emitter. Vite 7's
`reloadOnTsconfigChange` (`vite/dist/node/chunks/config.js`, called from the `change`, `add` and `unlink` handlers) treats any `*/tsconfig.json` event
as relevant: it invalidates all modules, clears the tsconfck cache and sends `full-reload` to every page. With 50+ machines editing, that fired constantly.

## Fix
New pure module `🔖️source-freshness/🎯️closure/🟦️.ts` (`createSourceClosureV1`): an event is admitted only if its path is
- a config dependency of the dev server (`server.config.configFileDependencies`, restart semantics unchanged),
- a module the server transformed (freshness registry), or a file in a directory it transformed modules from (atomic-save temporaries, new siblings),
- a file directly in the Vite root,
- a `[jt]sconfig*.json` that GOVERNS the app: the nearest `tsconfig.json` upward of every transformed directory (as tsconfck resolves it) plus the closure of its relative `extends` and `references`.

Everything else (ticket folders, other variants/products, `.cache`, `🗑️generated`, unrelated packages' tsconfigs such as cad) is dropped at the top of the
`fs.watch` callback, before any `stat` or event replay, so it costs one set lookup and cannot reach Vite. A created or removed tsconfig recomputes the governing
set (a nearer tsconfig can appear); edits use the cached set. No node_modules patching, no polling, no new dependency (own comment-tolerant tsconfig parser,
cross-checked against TypeScript's reader in the test). The gate applies whenever the freshness registry is wired (all serve configs via `semioSourceFreshnessVitePlugins`),
so every variant benefits.

Files:
- `🔌️vite-plugins/🔖️source-freshness/🎯️closure/🟦️.ts` (new)
- `🔌️vite-plugins/🔖️source-freshness/🟦️.ts` (registry `tracksDirectory`/`trackedDirectories`, gate in the watch callback, `FreshnessServer.config.configFileDependencies`)
- `📦️packages/🟦️typescript/🔌️vite-plugins/🟦️.ts` (re-exports)
- `🧪️tests/🎯️source-closure/🟦️.ts` (new: predicate unit tests, TypeScript-reader cross-check, real Vite server test)
- `🧪️tests/🧹️config/🟦️.ts` (mock freshness object gained the two new registry members)
(all under `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/`)

## Tests written
Predicate: governing tsconfig + extends + references admitted, unrelated/nested/ticket tsconfigs rejected; modules, siblings, root files, config deps admitted and
unrelated files rejected; a nearer new tsconfig recomputed; file-name recognition; parser equals `ts.parseConfigFileTextToJson` on fixtures.
Integration (real `createServer`, `watch: null`, the real freshness plugins, a temp sandbox with `app/` and `cad/`): rewriting `app/tsconfig.json` logs
"changed tsconfig file detected" (also proves the watcher is armed); five rewrites of `cad/tsconfig.json` afterwards add no such log.

## Run status
`repo capacity run --memory=1024 --cpu=1 -- repo test-file <closure test>` (ran on fleet machine g1-m15, bun test runner): 7 pass, 0 fail, 28 expects,
including the real Vite server test (own tsconfig reloads, five cad tsconfig rewrites add no reload). Not run: the existing `🧹️config` suite (its mock was
extended by two members) and a control run proving the integration test fails without the gate.

## Wasm / host
Wasm rebuild: not needed (host-side TypeScript only). The running 6081 host keeps the old behaviour until it is restarted by the coordinator; nothing was restarted.

## Open items
- Run the existing `🧹️config` suite and a no-gate control run when capacity allows.
- Extends via package specifiers (`@tsconfig/...`) are not followed (relative/absolute only); none is used in the closure today.

## Follow-up (coordinator gaps), same day

### (3) Package-name `extends`
`resolvePackageConfigurationV1` (closure module) walks `node_modules` upward from the tsconfig's directory and tries `<name>.json`, `<name>/tsconfig.json`, `<name>`. An extended or referenced JSON file is now admitted whatever it is called
(`inner.json` reached through `@scope/base`), not only `[jt]sconfig*.json`; the governing set is recomputed when the tracked-directory count changes. Test: "follows a package-name extends through node_modules"
compares the admitted set with TypeScript's own `extendedSourceFiles` of the parsed config. First version of that test failed (a `.json` file was filtered by name); fixed in code, not by weakening the test.

### (2) Red without the fix
I first bypassed the gate in the live tree for a few seconds and restored it at once; I will not do that again (the tree replicates to every machine). The control is `$T/vite-closure-control.test.ts` (no tree edit): the same real Vite server, once with the pre-fix
plugin (`semioSourceWatchVitePlugin` without freshness = ungated) and once with `semioSourceFreshnessVitePlugins` (gated). `repo test-file`: 2 pass, 0 fail. Ungated: 10 reloads from five rewrites of an unrelated `cad/tsconfig.json`; gated: 0.

### (1) The `🧹️config` suite and the routing bug
Root cause: `repo test-file` routed an unowned vitest file whose source is "plain" to `bun test` (`routeTestFilesV1`, the `vitest-unowned-node` branch). The config suite mocks `node:fs` with `vi.mock(..., async (original) => ...)` and `vi.importActual`, which Bun does not run
("original is not a function"). Two fixes, both declared:
- the dev module's project file `🧑‍💻dev/📦️packages/🟦️typescript/📋️project.json` now declares `metadata.semio.vitestConfigs` = its `🧪️tests/🎚️config/🟦️.ts`, so every suite that config includes (the config suite, and the closure suite I added to its `include`) routes to Vitest;
- schema-first rule in `🔬️test-file/🔣️.json` + `🧬️schema/🔣️.json`: new source kind `api` (pattern `sources.api`: `vi.hoisted`, `vi.importActual`, `vi.importMock`, `vi.doMock`, `importOriginal`, `vi.mock` with a factory). A Vitest file of that kind that no config owns matches no rule and is refused (`runner.undeclared`) instead of failing under Bun; `🧭️runner/🟦️.ts` classifies it (dom still wins).
Routing laws added in `🔬️test-file/🧪️tests/🟦️.ts`: the api source unowned is refused, owned runs as `vitest`, a plain `vi.mock` without a factory stays plain; the dev config owns the config suite and the closure suite (environment node).
Results (`repo test-file`, three files in one run): routing law 34 pass / 0 fail; closure suite 8 pass / 0 fail under Vitest; config suite routes to Vitest and runs 57 pass / 1 fail. The one failure is "vite config module graph > stays inside the declared module and source-byte bounds": 46 modules against `maxModules` 40.
That breach pre-dates this work (measured with the contract's own esbuild entry: 46 including my one new module, so 45 without it, still over 40); I did not raise the bound. Open item for the owner of `⚙️config-graph.json`: either shrink the config graph or restate the bound. My closure module adds one module to that graph.
Note: 25 repo files use the Vitest-only API patterns; the ones that are DOM or config-owned are unaffected, an unowned node one is now refused rather than failing under Bun.

### Files added since the first report
`🔬️test-file/🔣️.json`, `🔬️test-file/🧬️schema/🔣️.json`, `🔬️test-file/🧭️runner/🟦️.ts`, `🔬️test-file/🧪️tests/🟦️.ts`, `🧑‍💻dev/📦️packages/🟦️typescript/📋️project.json`, `🧑‍💻dev/🧪️tests/🎚️config/🟦️.ts`, `$T/vite-closure-control.test.ts`.
Wasm rebuild: not needed.
