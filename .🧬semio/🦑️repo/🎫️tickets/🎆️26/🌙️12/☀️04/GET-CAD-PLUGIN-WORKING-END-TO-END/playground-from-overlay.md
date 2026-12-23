# CAD playground from the frozen stage overlay

By reading only: nothing was built or booted. Read 2026-12-22, about 21:00.

Short names: `LIB` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`, `OSDEV` = `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev`.

## Premise to correct first

The overlay is not "HEAD plus our files". It is the **live tree as of its last sync, plus the staged files** (`LIB/🏗️build/🚉️land/🎭️stage-run/🟦️.ts:100` `withStageOverlayV1`, mirror of `✏️s`, `.🧬semio`, `🌎️hub` from live; `🪟️overlay/🟦️.ts` `landBuildOverlayV1` clones the other roots from live). The current stage (`…/scratchpad/st/stage.json`, title "frozen base", 227 entries) freezes only those 227 files. Everything else is live as of the last `repo stage …` run, and the next run pulls newer live changes in.

The overlay name is `st-<lane>-<6 hex of sha256(stage folder)>` (`🎭️stage-run/🟦️.ts:32`). The overlay of this stage is now `/Users/ueli/.l/3f08/st-agent-581eb8`. The earlier `st-agent-5f1ad8` was removed while I was reading.

## 1. Supported way: run `repo` against the overlay and capture it with `--source-cut`

No option of `stage` starts a playground. The existing route already works from any checkout root:

- `repo --repo <overlay> …` selects the root and exports `SEMIO_WORKSPACE_ROOT` (`⌨️cli/🧭️repo-cli/🚪️entrypoint/🦀️.rs:42-43,257`; `⌨️cli/🚪️entrypoint/🦀️.rs` around line 45-52). Without it the order is `SEMIO_WORKSPACE_ROOT`, `REPO_ROOT`, current directory (`⌨️cli/🧭️repo-cli/🔖️version/🦀️.rs:156-192`). The overlay has `package.json` with workspaces and `📋️project.json`, so it qualifies as a root.
- `dev playground … --source-cut` copies that root into a sealed snapshot, materialises a short overlay of it, builds components there, activates and serves (`LIB/🎛️commands/🛠️dev/🟦️.ts:69-97`, `📸️cut/🟦️.ts:87-110`, `🎮️playground/📸️prepared/🟦️.ts`).
- **`--source-cut` must be written out for `cad`.** Only `s react prototype` gets it by default (`🌱️birth/📸️cut-flag/🟦️.ts:4`, `defaultSourceCutOperands`). Without it the playground builds straight in the tree it was started from.
- After the first capture, `--source-cut=<64 hex>` reuses the sealed cut and ignores later changes of the overlay. `--serve-existing --renderer-source-cut=<digest>` only serves what was already built.
- There is no `--activated` option of `dev playground`. `ServeScript.runExisting` (`OSDEV/♻️activation/🌐️serve/🟦️.ts:90`) serves an existing activation of its own checkout and cannot select another root.

## 2. What the overlay has, lacks, and must not share

| Item | State in the overlay | Consequence |
|---|---|---|
| `node_modules` | real folder of links into the live dependency generation | see risk below |
| `.cache/b/{c,d,g,l,p,r,t}` | entries link into the live `.cache` | unit cache, compiler images, tools and dependencies are shared |
| `.cache/{f,w,t,command,…}` | own folders | set `SEMIO_MACHINE_STATE_DIRECTORY` to the live `.cache`, as the live door of `stage cargo` does (`🦀️cargo/🟦️.ts` `stageCargoSpawnV1`), so one set of machine state is used |
| `.🧬semio/…/⚡️cache`, `🎫️tickets`, `.nx` | links into live | shared; `.🧬semio`, `.cache`, `.nx` are not part of a cut |
| Python environment | `uv.lock`, `pyproject.toml` identical to live; environment is content addressed | no `uv sync` expected |
| Dependency stamp | a link, which the stamp reader rejects | the dependency gate must return early (build-owned `repo` call); if "provisioning dependencies" appears, **stop** (it would install through the links) |
| `✏️s/🧑‍💻dev`, generated sources, engine wasm | present (copied from live) | a cut captures `🤖️generated` and `🕸️bindings`; it omits plugin-modules, extension-modules and package `dist`/`pkg` |
| Ports | free port is allocated unless `S_OS_PORT` is set (`🌐️serve/🟦️.ts:157`); catalog names 6020; 6020 is free now | no conflict |
| Serve leases, products | keyed by agent session and cut digest | no collision with a live playground |
| `repo` binary | a tree that differs from the installed build can start a reinstall | set `SEMIO_REPO_SELF_REINSTALL=off`, or the binary could be rebuilt from the overlay |

Do not share: the overlay as a write target. Do not run any `repo stage …` on the same stage while the cut is being captured; the sync rewrites the tree. The stage lock does not cover the playground.

The capture risk named earlier here does not exist; see "Open points settled".

## 4. Disk, memory, reuse (estimates, not measurements)

- Free now: 25 GiB. macOS defaults: hard floor 15 GiB, soft 25 GiB (under soft the collector evicts). The cloned overlay alone needs 4 GiB free.
- Capture plus materialised overlay: about 1 to 2 GiB (APFS clones plus metadata).
- First `wasm32-wasip2` build of the CAD closure plus two engines: guess 6 to 12 GiB (the native CAD test lane is 11 GiB). It can reach the 15 GiB floor. Large holders: `/Users/ueli/.l/3f08/x/p-16c1dec9` 10 GiB (promotion image, not ours to delete), `.cache/b/r/m/u` 13 GiB, `~/.l/3f08/s` 16 GiB.
- Memory: 16 GiB, 10 cores. Component compiler grants have been 2 to 3 GiB each. Do not start it while core-rust's tests compile.
- Reuse: of 2440 unit-cache entries, none names `wasm32` or a `.wasm` output, so no finished native unit serves the wasm passes. Host units (proc macros, build scripts, the descriptor emitter) may match; not checked. A second run on the same cut reuses what the first one published.
- The retained cut lives under `~/.l/<hash of the overlay path>/c`. If the overlay is deleted, a sweep may treat that base as orphaned and drop the cut.

## Recommended sequence

1. Wait until core-rust's `repo stage cargo` has ended. Check `df -h /Users/ueli` (want at least 28 GiB free).
2. Check the overlay: `ls -d /Users/ueli/.l/3f08/st-agent-581eb8`. If the stage folder changed or the overlay is gone, take the path from the line `[stage] overlay …` of the latest run.
3. Start:

```sh
O=/Users/ueli/.l/3f08/st-agent-581eb8
cd "$O" && SEMIO_REPO_SELF_REINSTALL=off \
  SEMIO_MACHINE_STATE_DIRECTORY=/Users/ueli/Documents/semio/.cache \
  SEMIO_LANGUAGE=en \
  repo --repo "$O" dev playground cad react prototype --source-cut
```

4. Note the reported cut digest. Run no `stage` command on this stage before it appears.
5. Retry or restart with the same sources: the same line ending in `--source-cut=<digest>`.
6. Stop at once if the output says it is provisioning dependencies or rebuilding `repo`.

## Open points settled (21:45, reading only)

### node_modules

The capture works with the overlay's folder of links; no capture change is needed. The snapshot records a real `node_modules` folder as a link to itself (`📸️checkout-snapshot/🟦️.ts` `checkoutSelectorV1`), and materialisation builds a new folder of links for the root and every nested one (`📸️cut/🪟️overlay/🟦️.ts`, `landBindDependenciesV1`).

A different defect was real: in the overlay `✏️s/node_modules` and `🌎️hub/node_modules` were links to the live folders. 304 and 312 of their entries resolved into live sources, so tests, typechecks and a cut took workspace packages from live instead of the staged tree. Fixed in the TypeScript source: `stageBindNestedDependenciesV1` in `LIB/🏗️build/🚉️land/🎭️stage-run/🟦️.ts`, called by `withStageOverlayV1` after the mirror. No new `repo` binary; the next `repo stage …` run applies it. Test (not run): `🎭️stage-run/🧪️tests/📌️nested-dependencies/🟦️.ts` with `🔣️.json` and the Python oracle `🐍️.py`. Both TypeScript files parse.

**So run one `repo stage …` command on the stage after the change and before the capture.**

### TypeScript closure of the React bundle

`playground-web-closure.py` follows imports from the variant entry and the CAD extensions on the frozen base (ours live, every other file as in `a654c062bcc5`). It writes `web-stage.json` in the form of `consistent-stage.json`.

- Bundle: 2132 files; 189 foreign files to stage from the commit (3.1 MB). Together with the 231 Rust rows the union is 419, below the cap of 512 entries (32 MiB, paths of 256).
- 50 foreign new files have no commit version and stay live.
- These foreign files must also stay live, because the commit version does not satisfy an importer:
- `🧰️framework/📦️packages/🟦️typescript/🟦️.ts`
- `🧰️framework/🔨️modules/🕹️interaction/👆️gesture/🟦️.ts`
- `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🛤️lanes/🟦️.ts`
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🏷️source-layer/🟦️.ts`
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🟢️shared/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🖱️surface-menu/🟦️.ts`
- Unresolved on the frozen base and on live alike (build products): the Semio session package, `framework-editor-rs`, `framework-os-node-graph`, and three files beside the wgpu browser host. None is a source file of this repository.
- Generators and scripts reach 6661 files, 309 of them foreign. They do not fit under the cap and should stay live: live has only two broken names there (`NativeStorageObservationPortV1`, `NativeStoragePortV1` in the native-build storage cleanup command).
- To stay below the cap later: stage only files of this closure, never tests.
- Limits of the check: it compares named imports and resolves paths; it does not typecheck.

### Generated sources

442 files lie under `🤖️generated`; all are identical between live and the overlay. Only one is tracked (the flow browser declaration, different from HEAD), so the frozen base has no other version of them: the overlay and the cut take the live copies. Changed in the last 12 hours, apart from icons: the manifest and UI contract projections, the styling tokens and that declaration. The launch also needs the plugin catalog projection from its own graph task. Which generators the launch reruns was not traced.

### WASM ahead of time

`repo stage cargo … build --target wasm32-wasip2` does **not** give reusable units. `repo cargo` chooses the profile with the host target and no component list, while the component build uses `component-lean` for `semio-hub-cad-component` (opt-level s, 16 codegen units, no LTO). The same driver can be run alone:

```sh
O=/Users/ueli/.l/3f08/st-agent-581eb8
cd "$O" && SEMIO_REPO_SELF_REINSTALL=off SEMIO_BUILD_MODE=prototype SEMIO_LANGUAGE=en \
  SEMIO_MACHINE_STATE_DIRECTORY=/Users/ueli/Documents/semio/.cache \
  repo --repo "$O" "./🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📜️script.ts" \
  component --manifest "🌎️hub/🧩️compositions/📐️cad/🧩️component/📦️packages/🦀️rust/Cargo.toml" --facet model
```

It compiles and describes the component without transpiling. Not run. That the boot reuses these units from its cut (another source path) is expected from the shared unit cache but not verified. It does not cover the two engine builds.

### Disk now

16 GiB were free at 21:40, against a hard floor of 15 GiB. Do not start the component build or the playground before at least 28 GiB are free.

### Order

1. Wait for core-rust's rounds; free disk.
2. Add `web-stage.json`'s `staged` rows to the stage and run a `repo stage …` command once.
3. Optionally run the component command above.
4. Start the playground with `--source-cut`.

## Boot script (prepared about 22:50, nothing started)

`boot-cad-from-overlay.sh [all|component|serve]`, `CUT=<digest>` to retry on a captured cut. Its checks ran once as a dry run (without the process and memory limits) and passed.

Checks before each phase: free disk, no `repo stage|cargo|test|test-file|dev` process, staged files equal in the overlay (a rewritten `Cargo.lock` is only noted), overlay not synced again, no package link into live sources, available memory and normal pressure.

Limits (environment overrides): stop at 13.6 GiB; start phase 1 at 20 GiB, phase 2 at 21 GiB (estimates); 5400 MB available.

Serial growth: `serial-growth.json` is only read for `generation3d`, `bim` and `process3d`, so an entry for `cad` would change nothing. The script sets `CARGO_BUILD_JOBS=1`, which stops the extra compiler slots.

### Phase 1, wasm component

- `semio-hub-cad-component` for `wasm32-wasip2`, profile `component-lean` (opt-level s, 16 codegen units, LTO off, no debug info).
- Manifest closure: 495 workspace crates plus registry crates (optional dependencies not counted). The four extension components add 2 crates each and are built in phase 2.
- The command also describes the component, which needs the host descriptor emitter.
- Duration: not measured for wasm. 495 crates at about 3 s (seen natively) is about 25 minutes at one job; large units and the emitter come on top.
- Memory: largest measured wasm library units are `semio_s_artifact_stdio_semio_cad_member` 1830 MiB and `semio-hub-cad-editor-app` 2337 MiB (release). The component link was measured at 8036 MiB with thin LTO; with LTO off it is not measured.
- Disk: estimate 3 to 6 GiB.

### Shared with the live checkout

- Shared: unit cache and lanes (`.cache/b/r/m` is a link), the store `~/.cache/semio/cas`, machine state (`SEMIO_MACHINE_STATE_DIRECTORY`), `.🧬semio` cache and tickets, package links into the live dependency generation, the `repo` binary, host capacity.
- Own: all sources (clones made at the last `repo stage` run).
- Live edits have no effect until a `repo stage` run syncs the overlay, which brings in every live change. After the cut is captured they have no effect on the boot.
- The boot writes generated catalog and descriptor files into the overlay; a sync replaces them with the live ones. Run no stage command before the cut digest is printed.
- A dependency reinstall in the live checkout can change what the package links point to.

### Browser and stop

- Origin `http://127.0.0.1:6020` (`S_OS_PORT`); ready line `[dev] serving cad for agent <id> at http://127.0.0.1:6020`, echoed by the script as `READY`.
- Stop with Ctrl-C or `kill -TERM <script pid>`; then `lsof -nP -iTCP:6020` must be empty. That TERM also ends the Vite child is not verified.

### Disk

Private bytes (what deletion frees): lane `p7bc0e` 6.48 of 10.81 GiB; lane `p579a3` 3.37 GiB (written since 22:40 while the check pid 92221 runs; not ours to delete then); retained cut `~/.l/3f08/c/ff4f921a0dba` 1.40 GiB (owner unknown); ticket `🗑️generated` 0.14 GiB; scratchpad 0.05 GiB.

## Boot failure of 23:16: incomplete overlay

Error in `playground:stage:catalog`: `Registry source root requires nofollow directories: ✏️s/🔌️plugins/🎞️animate`.

Cause (from folder birth times and `native13.12.log`, which ended with exit code 130 while refreshing the overlay; the kill itself was not observed):

1. A stage run sets the real folders (`✏️s`, `.🧬semio`, `🌎️hub`) aside, lets the land build run, then puts them back. The land build also cloned the whole `✏️s` again, because staged Rust adds the Rust roots; that copy was thrown away and made the window about 100 s long.
2. Killed in that window, the overlay holds a half `✏️s` and the good one stays set aside.
3. The next run deleted the set-aside folder, took the half one as warm and applied only journal rows to it.

State found: 24 of 36 plugins absent (since cloned by hand), `📕️norm` still lacked 38,885 files and `✏️s/AGENTS.md` was missing. `🌎️hub` was complete. Other missing files were newer than the last sync.

Cure for this overlay: one stage run with `--resync` (full walk in place, keeps equal files, adds the nested `node_modules` links). The check is the file comparison of live against overlay for files older than the last sync.

Fix in `🏗️build/🚉️land/🎭️stage-run/🟦️.ts`: set-aside folders are put back; the sync record is dropped before a folder is mirrored from nothing; the land build no longer clones real folders. Test `🧪️tests/📌️interrupted-run/{🟦️.ts,🔣️.json,🐍️.py}`; its two cases failed before and pass after when run as a plain bun script with a shim for `bun:test`. Not run through `repo test-file`.

Retry: no source cut was captured (the failure is before the capture), so there is no `CUT=`. The 23:17:49 attempt reached the catalog stage without compiling anything, so the finished tools are reused.

Catalog stage: it discovers packages across the whole repository and rejects any source root that is absent or a symbolic link, so the folders must be real and complete. Later stages read a source cut of the same overlay.

## Second stop (23:37): every descriptor stale after the app channel bump to 26

Commit 782 raised `APP_CHANNEL_VERSION` to 26; all component descriptors still say 25, so the dev catalog withholds all 75 plugins, the deployed playground rows are empty and the boot closure cannot find `cad`. The playground build compares the committed descriptor pair and refuses a differing one; only `components describe` replaces it.

Fallback: boot script step `describe` (cad and its four extensions), then copy the rewritten pairs to live before any stage sync walks the whole tree, then `serve`.

Root fix (live; overlay copy pending): `📇️registry/🩹️readmission/🟦️.ts` takes the variant's closure from the build inventory, describes the withheld plugins of that closure, regenerates the catalog and refuses if one stays withheld; both playground flows in `🎛️commands/🛠️dev/🎮️playground` call it after the catalog stage. A retained source cut (`CUT=`) is not re-described. Test `📇️registry/🩹️readmission/🧪️tests` (three cases, run as a plain bun script). Not verified: a real boot through this path, in particular that the playground invocation may run the description in process.
