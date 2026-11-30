not ready: H287 stages compile-proven only for flow (package_asset) + framework workspace so far; (a) overlay fix staged (H309/stage-1, stage-2); #[path] ownership added to H304/stage-1 (untested). Gate check pending (train). Lane retired at context limit; a fresh lane continues (H311+).

# Result H309 (continues H304)

## (a) repo cargo inside a land overlay: causes found and fixed (reproduced step by step in a real overlay)
1. Overlay store: with SEMIO_MACHINE_STATE_DIRECTORY=<checkout>/.cache (H304 worker already sets it) the "reset intent required" error is gone; the mirrored .cache is not the cause.
2. "Preparation input follows a symlink": the overlay linked `.cargo` (the Cargo configuration folder is a custody input). Fix: `.cargo` moves from overlay.links to overlay.inputs (copied).
3. "Preparation input escapes its repository" (program capture of a recipe): nested `node_modules` of cloned top folders (`🌎️hub`, `✏️s`) stayed links to the live generation whose workspace packages are live paths (✏️s 169, 🌎️hub 5, 🧰️framework 131). Fix: `landBindNestedDependenciesV1` binds them like the root one, and `landBindDependenciesV1` maps workspace packages of every cloned top folder (not only 🧰️framework/.storybook).
4. Dependency code reported by real path below the machine state directory (live generation) is refused by `cargoPreparationProgramRootV1`: it now admits a path with a node_modules segment below the declared machine state directory.
Owner registry / profile owner: no failure once SEMIO_WORKSPACE_ROOT is the overlay (owners are checkout-relative).

## Stages (bases = live 21:00 11/29)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H309/stage-1 (3 files): 🚉️land/🔣️.json (.cargo input), 🔬️gates/🟦️.ts (nested binding), 🧪️tests/🟦️.ts (2 tests). Conflicts with H288/stage-1(b) / H313/h288-stage-1 on the same three land files: land H288 first and restage with --rebase, or this first and rebase H288.
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H309/stage-2 (2 files): preparation custody 🧾️custody/🟦️.ts + its test.
Neither typechecked nor tested on a worker yet (fleet gate answered requeue in this window); tests written but not run.

## Proven (coordinator, one process, nice 10, patched overlay ~/.l/3f08/w-bbbbbbbbbbbb = live + H287 bundle, SEMIO_WORKSPACE_ROOT=overlay)
- `repo cargo --store=shared --configuration=prototype -- check -p semio-os-kernel-dsl-derive` Finished (root workspace).
- `repo cargo ... check --manifest-path ✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.toml -p semio-s-artifact-flow-flow-schema --lib` Finished in 6m08s with H287 stage-1..3 + live (package_asset shape, wasm32-wasip2 plugin workspace).

## #[path]/include! ownership (coordinator request, RCF probe)
H304/stage-1 ownership module now follows `#[path = "..."]` and `include!("....rs")` from every target file and src/lib.rs|main.rs (bounded by rust-change policy limits.maximumMountedFiles=64) and adds the directory of each mounted file as a source root of the mounting crate, so \`semio-plugin-host-guest-laws\` owns the RCF probe. Fixture (🌎️hub/probe mounted by hubapi) + Python oracle extended; the oracle prints the right owners; the TS test was started (repo test-file on the proof overlay) but had not finished (capacity wait). RCF probe itself (scripts T/🧰️scripts/H295) NOT run.

## Still open
- Background (maybe dead with this turn): driver T/🧰️scripts/H309/drive.sh (41 repo cargo checks, one per workspace, in overlay ~/.l/3f08/w-bbbbbbbbbbbb, log W/🗑️generated/H309/driver.log, per job drv-N.txt). Done: job1 framework (compiler-resources, value-derive-resources) exit 0; flow exit 0 (earlier probe). Job0 root failed only because the package list mixed workspaces: rerun root with -p semio-os-run -p semio-os-dsl -p semio-os-mcp-workspace -p semio-renderer-wgpu-test-support -p semio-renderer-wgpu-asset-authority, and registry in the framework job. Remaining: hub, playground, fem2d, en1996, ifc, pdf, bim, 30 more plugin workspaces. Each job 10-20 min (snapshot + preparation + compile). Rerun: remove drv-N.done of unfinished jobs, run drive.sh (it skips done jobs). Errors found so far: none (no compile error in the H287 stages yet).
- Run on a worker with H309/stage-1+2 landed (the overlay builder is live code), or keep using the patched overlay (rebind done by hand).
- Tests of stage-1/2 (land tests, custody test) and typecheck never ran.
- Land order: H309/stage-1, H309/stage-2 (both before any worker acceptance), H304/stage-1, then H287 1+2, then 3. stage-1 touches the land files H288/stage-1 also edits: rebase.
- Scripts: T/🧰️scripts/H309/{walk,scope,owners,ws}.ts, drive.sh. Delete T/🧰️scripts/H304/proof and W/🗑️generated/H309 when done; remove overlay ~/.l/3f08/w-bbbbbbbbbbbb.
