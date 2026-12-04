ready to land: /Users/ueli/semio-wave-sp/1203/GI1/stage (queued after LP1b; the stage stacks on LP1's four files, door rebased on the live launcherPathOperands edit)

# GI1: overlay gates must read only the overlay

## Root cause
`repo land` runs gate orchestration (landTestFilesV1, runTestFileCliV1, typecheck, suite-law) IN the land process from lazily imported LIVE tool modules; the overlay is only the cwd/root of spawned children. A peer edit mid-landing tears that module graph (frozenOriginOfV1 not found). LP1's tool image fixes this from the next landing on, so LP1b lands from the previous tool. GI1 closes the remaining paths.

## Leak paths (each proven with a minimal repro in an overlay)
1. In-process lazy tool imports: the LP1 domain (probe/r1 shows the torn graph).
2. Overlay links `🌎️hub` and `.🧬semio` point at live; Bun realpaths symlinks, so a hub module's relative import of framework code loads LIVE framework modules (probe/r1).
3. cwd/env: PWD, OLDPWD, INIT_CWD, SEMIO_WORKSPACE_ROOT named live in gate children.
4. Baselines (tests `landBaselineV1`/`measure`, typecheck `landTypecheckLiveV1`) ran on the moving live root; the remote worker replica is live too.
5. Bun transpiler cache: byte-keyed, no content leak (probe/r3), BUT a run in a fresh overlay with the cache on resolved a module to the deleted overlay `boot-LP1` (stale resolution); with `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0` the same run passes. Keep the variable at 0 for overlay gate runs (not changed here).

## Fix
- `🪟️overlay/🔒️guard/`: schema-first policy (`🔣️.json`, `🧬️schema`), Bun preload plugin (`📜️script.ts`) that remaps live-root paths of the cloned roots to overlay twins (onResolve+onLoad), writes witness JSONL, strict mode `SEMIO_LAND_GUARD=strict`; linked data roots and `.cache`/`node_modules` are allowed stores. Installer writes `.land-overlay-origin.json` and patches the overlay's own `bunfig.toml` (a link becomes a real file); no-op until the live tree holds the preload.
- Gate children get overlay PWD/OLDPWD/INIT_CWD/SEMIO_WORKSPACE_ROOT; the tests gate prints a bilingual notice of recorded escapes.
- `landBuildBaseTreeV1`: frozen base tree = overlay clone with staged paths reverted to recorded originals, used by the tests and typecheck baselines (remote worker skipped when a tree is given). The baseline tests treat `.base` as live.
- Baseline test files get `setDefaultTimeout(60000)`: the clone adds ~2.5 s (measured, probe/time-base.ts) and the old 5 s default failed under load 30-60; this is a per-test load allowance, no gate budget was raised.

## Proof (overlay `boot-GI1`, nice 10, BUN_RUNTIME_TRANSPILER_CACHE_PATH=0)
- Guard law test 18/18: Python oracle (`🐍️.py`: closure/specifiers/classify/tree/bunfig) plus TypeScript `ts.preProcessFile` as third-party check; no-guard control shows live paths, guarded run shows zero resolved paths outside the overlay, injected-outside-path negative control is caught, strict mode refuses, mutation check.
- Land tests 75/75, image tests 9/9, baseline tests 16/16, typecheck baseline tests 14/14.

## Limits (documented, not fixed)
Fleet-worker verdicts on the replica; the bench gate on live; helper scripts spawned from the tool root; `🌎️hub` and `.🧬semio` remain live data; `import.meta.url` data reads of live-identity modules; processes whose cwd is not the overlay.
