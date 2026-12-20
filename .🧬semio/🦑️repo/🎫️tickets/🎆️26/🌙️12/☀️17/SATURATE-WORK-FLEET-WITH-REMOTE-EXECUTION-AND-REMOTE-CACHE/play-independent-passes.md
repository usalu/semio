# Play passes independent of the engine crates (2026-12-19, g1-server)

Status when written (about 04:50 CET): builds are RUNNING in the background and none has finished yet. No pass is green yet and no `dist` exists. One real source error was fixed. Numbers below are what was measured so far; nothing is invented.

## 1. Which passes do not need flow, drawing, draw plugin or puzzle

Method: `cargo metadata` (offline, through `repo cargo`) per workspace, transitive closure over path dependencies of the component crate(s) of each pass, matching `flow|drawing|draw|puzzle`.

| Group | Passes | Verdict |
|---|---|---|
| hub (`component-pass-hub`) | 46 components | 41 independent. NOT independent: `semio-hub-draw-component`, `-flow-component`, `-puzzle-component`, `-stdio-component`, `-stdio-semio-component` (they pull the draw/flow/puzzle apps and `stdio-semio-drawing/flow`) |
| process extensions | metal, robotic, concrete, wood (4) | independent of the engines; closure holds only `semio-os-flow-geometry`, `-flow-mesh` and the `stdio-semio-drawing/flow` artifact schemas (not `semio-os-flow-drawing`, not the draw plugin) |
| cad extensions | aec-building-structure, spatial-shape, aec-building-energy (3) | independent (no flow/draw name in the closure) |
| cad aec-building | 1 | independent of the engines; holds the `stdio-semio-drawing` artifact schemas only |
| playbook procedural | 1 | independent (metadata not readable offline, cold registry; judged by the same layout) |
| imperative extensions | control, text, effect, logic, math (5) | independent |
| sourcing extensions | slabs, windows, beams (3) | independent |
| sourcing composition (`🌎️hub/🧩️compositions/🪵️sourcing`) | 1 | independent (metadata not readable offline) |
| flow extensions | 9 passes (`component-pass-flow-extension-*`) | NOT independent (flow engine and drawing closure); left to the engine agent's chain |

So 19 of the 28 passes (18 workspaces plus a 41-component subset of the hub pass) are independent. Release jobs: independent are `stdio-catalog-definition`, `describe-tool`, `native-transpile`, `font-assets`, `fonts`, `support`, `canvas-runtime-assets`, `surface-wasm`, `editor-wasm`, `graph-wasm`, `map-tiles` plus the 3 prerequisites; NOT independent are `flow-wasm`, `puzzle-wasm` and `bundle` (consumes both). Surface, editor and graph wasm and the native transpiler were already built in `play-native-fallback-build.md` (units are in the cache).

## 2. How the passes are built

`repo cargo --store=shared --configuration=release -- build --locked --target wasm32-wasip2 --manifest-path <workspace>/Cargo.toml [-p <component> ...]`, no `--jobs`. `--configuration=release` replaces `--profile release` (the wrapper refuses `--profile release` together with `--configuration=prototype`, which is what the task text suggests). Three concurrent runs (coordinator is load bound):

- lane A: hub subset, 41 `-p semio-hub-*-component` (list in `🗑️generated/play-indep/hub-subset.args`)
- lane B: queue `q1.list`: process x4, cad x4 (p-10 ... p-17)
- lane C: queue `q2.list`: imperative x5, sourcing x3 (p-19 ... p-26), then playbook (p-18), sourcing composition (p-27), then p-19 again (rerun after the fix in section 4)

Scripts (kept): `play-independent-pass.sh` (one pass, log in `🗑️generated/play-indep/<name>.log`, reruns only on capacity tempfails, never on `error[E`, lock errors or missing files) and `play-independent-queue.sh` (sequential queue over a list file). Logs are tool output and go with the folder `🗑️generated` when the ticket closes.

`repo run @semio-tech/semio-tech-play:component-pass-*` and `repo run semio-framework-canvas-font-assets:build` do NOT work: the resident service dies in the graph-slice read with `RepoError invalid native-build.storage.native-receiver-has-neither-fixed-dir-nor {"directory":".cache/b/g","detail":{"entries":["native"],"m":[]}}` (`removeEmptyNativeReceiverShellV1`, reference acfe8207, `cleanup/🎛️command/🐚️shell/🟦️.ts`). Cause: the graph receiver directory `.cache/b/g` holds a real `native` directory (graph store content, 26 MB `directories.json`, 5424 lock closures, dated 2026-12-17/18) next to the missing receiver root `m`; the shell cleanup refuses a stray sibling entry instead of quarantining it. Not fixed here: it is the graph-storage owner's area and the directory holds data that must not be removed or moved by me. The 14 release jobs therefore could not be run as tasks in this pass; the wasm and transpiler units are cache hits from the fallback build anyway.

## 3. Results per pass (so far)

| Pass | Result | Duration | Offloaded vs local | Workers |
|---|---|---|---|---|
| hub subset (41) | running, 2 h 40 min so far, lock refreshed, no `error[E`; component crates (stdio, pdf) already compiling; 9 capacity tempfail rounds | open | see below | see below |
| p-10 process-metal | running, 2 h 40 min so far, no `error[E`; 5 tempfail rounds | open | | |
| p-11 ... p-17 | queued behind p-10 (first attempt failed in 0 s on my wrong `--profile`, rerun by the queue) | | | |
| p-19 imperative-control | FAILED once with `E0422` (fixed, section 4), rerun queued at the end of lane C | 1 h 45 min to the error | | |
| p-20 imperative-text | running, 0 errors | open | | |
| p-21 ... p-27, p-18 | queued | | | |

Offload evidence: `repo remote-execution status` reports server counters `completed 2634`, `failed 2`, `retried 71`, `refused 64`, `executing 3` (04:50; it was 10 executing at 04:10). Fleet at the same time: the workers are free (CPU 11 to 50 %, memory 7 to 8 GB free each); only a handful of units run remotely at any time. The limit is the coordinator, not the fleet: every pass logs the same loop `unit needs more memory than this machine carries and waits for a larger one ... no larger machine claimed it within 21 s ... compiles here alone under the memory warden` followed by `[admission-tempfail] ... parent memory wait limit reached ... not a compile error` and a rerun of Cargo by `repo cargo` (hub 9, p-10 5 such rounds). Per-unit counts of offloaded vs local units and per-worker counts could not be taken from the run logs (no per-unit line says where a unit ran); `repo cargo --capture=<file>` for a finished run will give them, to be added when the first pass finishes.

Other observations:
- Grant starvation: `[capacity] waiting 341s for cargo: not enough free memory (need 1920 MB; ... 2457 MB charged for compressed and swapped memory ... 4096 MB floor ... short by 1460 MB)`: three concurrent passes plus other agents' cargo runs keep the coordinator at its floor; a fourth lane would only queue.
- A new lane waits for the lane pool (`the lane pool waits for room for a new lane`, 2 running) before p-20 could start.

## 4. Source fixes

1. `🧰️framework/📦️packages/🦀️rust/🦀️.rs` (facade crate `semio-framework`, `pub mod kernel`): missing re-exports `MountedDownloadControlEvent` and `WindowSelectionControlEvent` from `semio_framework_kernel` (defined in `🧰️framework/🔨️modules/🎠️kernel/🦀️.rs` lines 849 and 855, used by the plugin reactor `wit-bridge/🪢️bridge/🦀️.rs:412-413`). Error: `E0422 cannot find struct ... in module semio_framework::kernel`, hit by the imperative pass (p-19) and therefore by every plugin pass that links the reactor. All 139 `semio_framework::kernel::<Name>` paths used anywhere under the products plugin tree were checked against the facade: none other is missing. Test: the compile of the passes is the test (a path use of both types exists in the bridge); no language-agnostic test added for a pure re-export.
2. `🌎️hub/Cargo.lock`: the lock lagged two path rows (`semio-os-mcp-wire`, `semio-framework-value-native-decoding`); `--locked` refused (`cannot update the lock file`). Refreshed by the sanctioned operation `repo cargo ... -- update --workspace --manifest-path 🌎️hub/Cargo.toml` (0 packages relocked, the diff is the two path rows; backup in `🗑️generated/play-indep/hub.Cargo.lock.before`).

No orphaned module and no stub was needed so far; the orphan audit (`orphaned-rust-modules.md`) was not required for these errors. More source errors are likely in the later passes (extension crates compile after the shared closure, which is only now being passed).

## 5. Open and next

- The background lanes keep running (`🗑️generated/play-indep/*.log`, last `exit` line of the log is the verdict). Read with `grep -E "^exit|error\[E" <log>`.
- Machine-wide: coordinator memory admission (`need 1920 MB` for the orchestrator, grant growth rounds that fail with `admission-tempfail`) is the pace setter; fleet execution slots are idle. A higher offload share for units that are refused beyond the local memory grant (they are offered to the fleet and unclaimed within 21 s although workers are free) is the lever, not more lanes.
- `repo run` blocked by the graph receiver shell (section 2).
