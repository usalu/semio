# Lowpoly page from the stage: sources, script, runs

## Sources of the stage `~/.lp/stage`

- Base: the sealed cut `~/.l/3f08/c/e1e3a83f005a` (16:16). Rust, Cargo and data files are the coordinator's. I restored `.ts .tsx .css .js .mjs .cjs .svg .md` to the cut byte for byte (`stage-restore-cut.py`: 97 files differed because an aborted newest-wins pass had laid peer versions, 3 extra files removed; now 0 differences).
- Repairs from peers or the live tree: none needed. The cut links without them (see run 1). `stage-frontend.py` now only repairs: for a file the page graph reads and the stage lacks, it takes the newest version of the live tree or of g1-m17, g1-m21, g1-server that is not newer than the cut time (`SEALED_TIME`, 16:16). Present files are never replaced. `REPLACE=1` selects the old newest-wins mode (live wins ties; World3dHost, ShellHost gesture-keys and the lowpoly plugin from the cut when live changed after `CUTOFF` 21:00). That mode is slow (about 3000 of 3700 files are newer on the peers by mtime alone, mostly with identical bytes), so it is not the default.
- `node_modules`: APFS clones (`cp -cR`) of the live install (live `bun.lock` equals the stage one), merged into the existing stage `node_modules`, nested package folders cloned, 619 workspace links redirected into the stage, 8 links of the root install redirected to the stage's own copy (no second React). Script: `stage-modules.py`. The live tree is not written.
- Native transpile tool (`.cache/b/p/m/browser/prototype/tools/native-transpile/darwin`, a built binary): cloned from the live products root by `stage-site.sh` when a real `.wasm` is given and the stage lacks it.

## Scripts (all in this ticket folder)

- `stage-site.sh <component.wasm | published module folder> <destination>`: modules and sources (`LAY=1`), link check, component publication, catalog from the component's descriptor, styling, session, activation, runtime assets, Vite bundle (under `lockf ~/.lp/stage.lock` and `granted.sh 2560`, `bun --smol`, `BUN_JSC_forceRAMSize=1200000000`, no source map, no minify), site publication. Refuses the promotion folder and less than 18 GiB free. Exit 5 link problems, 8 component descriptor stale for this host, 6 bundle, 7 publish. `LINK_ONLY=1` stops after the catalog, `SKIP_BUNDLE=1` publishes the last bundle.
- `stage-component.ts`: support files and transpile/receipt of the component with the code of the stage (adapted from `claude-pane-support.ts` and `claude-pane-publish.ts`, root is a parameter). A folder of already published modules is cloned instead of transpiled.
- `lowpoly-catalog.ts` (rewritten: the old one needs a script invocation that the repo runner issues; it now renders and publishes the catalog and its receipt directly and prints withheld plugins), `stage-graph.ts` (module graph reader), `stage-frontend.py`, `stage-modules.py`, `stage-restore-cut.py`.

## What was run

1. Linker on the stage (`bun lowpoly-linkage.ts`, cwd stage): 2433 modules, no problems, exit 0 (6.8 s). The live tree duplicate of `capturePointerIfDownV1` is not in the cut.
2. `stage-graph.ts` over page entry, Vite configs, site, and the scripts: 3749 files, no unresolved reference except a literal `x.mjs` string in repo tooling.
3. `stage-frontend.py` (repair mode) against the three peers: nothing absent, 0 changes.
4. `stage-site.sh <live published lowpoly folder> out` (the last built component exists only as published modules, no `.wasm`): linkage passes, support files and component cloned, catalog generated from its descriptor: lowpoly is withheld, `stale-channel descriptor 27 host 28` (so are the 25 and 27 channel plugins). Script stops with exit 8. The session step cannot run, so the bundle was not run.

## Result

Linked state reached. The last built component does not match the host (channel 27, host 28), so the Vite bundle was not run. It needs a component built from the same cut. Disk free during the runs: 22 GiB.

## Type merge and page base (29 December)

- Type checker: `stage-types.sh [<root>] [<report.json>]` runs the native compiler (`@typescript/typescript-darwin-arm64`, GOMAXPROCS 2, GOMEMLIMIT 1GiB, single checker) under a 3584 MB grant; measured peak 3.27 GB (31 s on the page graph). `stage-types.ts` no longer uses the JavaScript compiler (9 GB). `stage-types-summary.py`, `stage-compare.py` (stage, live and peer version of a file), `stage-lay.sh`, `stage-scan.sh`, `stage-fix.sh` are the experiments below.
- Evidence for the base (page graph incl. type-only imports, errors outside repo tooling / all): 16:16 cut as sealed 194 (its shell generated types are older than the peers' 27 December version); live now 154; 14:47 cut 187, 123/161 after closing its gaps; 16:16 plus peer files not newer than 16:16: 87/133 (95 before the type-only graph); same cut capped at 18:00 93, 20:00 116, 21:00 139; forcing the newest version of every erroring file 120. The fleet newest is mid-refactor, so no later state is consistent. Base: the 16:16 cut. `~/.lp/page` is the coordinator's copy of it.
- In `~/.lp/page`: snapping files from live (vertex-snap, instance-layers, instance-node, scene-gumball, gumball-model, gumball, both tool-run-trace, color) and these repairs: shell-core-state `browserOpeningRef.starting`, ShellHost tsx `browserReopening` (core/shell-uri-documents renamed `folderReopening`), document-transfer scope returns `id`, input-funnel import and `pluginId` of the runtime key, document-load-effects dropped-pick owner and no `setPreview`, pending-picture and webp-orientation, route-and-chrome, LanguageSwitch, WindowSearch, HostActivity, kept AcquiredPluginSourceV1 `sourceRebuiltAt | null`, worker `ArtifactState` import.
- Left: Canvas2dHost (consumer ahead of its scene hook; live needs newer canvas engine methods `fittedView`, `nudgeKeyDown`, so it stays at the cut: paint and UV windows), WorldTerrainLayer extra `locale` prop, InkCanvasHost pointer, AgentBridge Uint8Array typing, store worker typing, repo tooling, engine packages, shell generated type file, pixels tiles.
