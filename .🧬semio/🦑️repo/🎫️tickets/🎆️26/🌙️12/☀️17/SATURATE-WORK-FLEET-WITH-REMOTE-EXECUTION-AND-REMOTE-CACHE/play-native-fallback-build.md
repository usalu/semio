# Play native fallback build (2026-12-18, g1-server)

Result: `🏢️semio-tech/🎡️play/dist` was NOT produced. The native build machinery works and runs through the unit-cache chain with fleet offload and remote cache, 3 of 5 wasm engines are built and published, the native transpiler is built, 3 further passes are partly through, but the bundle is blocked by a source file that exists nowhere (section 6), which also blocks the flow engine, the puzzle engine and the 9 flow extension passes. Vite was run end to end on the real config: it transforms 686 modules and then stops at the puzzle engine (`Could not load .../wasm-packages/<puzzle>/semio_puzzle.js`).

G = `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/🗑️generated/play-native/` (all scripts, logs, the image, `m/` mount).

## 1. Commands (exact)

Case-sensitive build volume:

    hdiutil create -size 150g -fs "Case-sensitive APFS" -type SPARSE -volname semioplaynative -ov G/cs
    hdiutil attach -nobrowse -mountpoint G/m G/cs.sparseimage          # diskutil: Case-sensitive APFS
    # 23 GB used at the end; every CARGO_TARGET_DIR is G/m/<name>/t, CARGO_BUILD_BUILD_DIR G/m/<name>/b

Tools: `wasm-bindgen` 0.2.129 (Cargo.lock version; `~/.cargo/bin` has 0.2.126): `rustup run stable cargo install wasm-bindgen-cli --version 0.2.129 --locked --root G/tools`. `wasm-opt` 130 (the pinned one): `~/.bgm/b/node_modules/.bin/wasm-opt`. Bun: `~/Library/Caches/semio/runtimes/bun/*/bun`. Cargo: `~/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/cargo`.

Chain (`G/chain.ts`, run with the pinned bun): imports `nativeFallbackChainV1`, `nativeFallbackEnvironmentV1`, `nativeFallbackJobserverV1` (`🛟️native-fallback/🟦️.ts`) and `privatePoolV1` (named fifo, 31 tokens + `CARGO_BUILD_JOBS=32`) and spawns the command. Added on top: `CARGO_TARGET_DIR`/`CARGO_BUILD_BUILD_DIR` on the image, `SEMIO_UNIT_CACHE_LANE=pa` (lane `pb` for the second run, so wrapper events are separable), `SEMIO_UNIT_CACHE_SLOTS=5`. The `frame` argument is refused for the live checkout (`Retained Cargo source checkout required`), so unit keys of this build are not shared with other machines' snapshot frames (they still hit through the machine-local root `~/.cache/semio/native-fallback/u` and the remote cache).

`G/cargo-run.sh <name> <target-subdir> <cargo args>` = `bun chain.ts <chain-dir> cargo ...` with `set -o pipefail` and the rerun loop of the fallback (`[admission-tempfail]`, killed runs; never after `due to N previous error`, `error[E` or `couldn't find file`). Invocations:

    # engines (arguments of wasmCompilerSelectionArgumentsV1)
    cargo build --locked --lib --profile release --target wasm32-unknown-unknown --manifest-path <component>/Cargo.toml
    # pass 1 (hub, 46 components) and 27 extension passes of nativeBuildPipelinePlanV1 (G/plan.json, G/passes.list)
    cargo build --locked --profile release --target wasm32-wasip2 --manifest-path 🌎️hub/Cargo.toml -p semio-hub-animate-component -p ... (46)
    # native transpiler
    cargo build --release --bin semio-native-transpile --manifest-path .../🦀️native-transpile/Cargo.toml
    # post-link
    bun G/engines.ts G <ids>      # wasm-bindgen --target web --typescript --out-name <base>, wasm-opt -O for flow; writes the products-store path of frameworkOsEngineDeliveriesV1
    SEMIO_NATIVE_TRANSPILE_BIN=... SEMIO_WASM_OPT_BIN=... bun G/modules.ts G   # real transpilePluginComponentModulesAsync + wasm-opt + shim + probe + descriptor + bridge
    G/vite.sh   # vite build --mode release --minify esbuild --config 🏗️builder/🌐️vite/🟦️.ts --configLoader native, SEMIO_BUILD_MODE=release GIS_MAP_TILE_SERVE_MODE=bundle SEMIO_VITE_CACHE_DIRECTORY=.cache/b/p/m/vite-cache

The 14 release jobs and the three prerequisites were not run as jobs (the scripts refuse to start without the repo launcher: `Original parent Script process invocation required`). Their products: assets icons, the generated stdio/catalog files, the map tiles `0..14` and the stdio catalog `.bin` already exist in the tree; the five wasm jobs are the engine builds above; `describe-tool` and `native-transpile`: the transpiler is built, the describe emitter is not needed because the module probe supplies the semantic descriptor; `fonts`, `font-assets`, `support` (preview2 vendor + shard worker are written by `modules.ts`) and `canvas-runtime-assets` were not needed by vite up to the point it stopped.

## 2. Built

| Item | Result |
|---|---|
| surface engine (`framework_surface`) | built, 94 s on the retry (units mostly cached from the first attempt), bindgen + published to `.cache/b/p/m/browser/release/wasm-packages/c31d...` |
| editor engine | built, 67 s on a cache-warm retry, published (`901f...`) |
| graph engine | built, 1123 s, published (`0eac...`) |
| native transpiler | built, 113 s on the retry; `G/m/h-transpile/t/release/semio-native-transpile` |
| flow engine, puzzle engine | blocked (section 6) |
| passes 1 to 9 (flow extensions) | blocked (section 6) |
| pass 0 hub (46 components), passes 10 to 13 | running when this report was written: hub 1052, p-10 1385 units; not finished, no component `.wasm` yet, so `modules.ts` has run for none |
| dist | none |

## 3. Wall time and unit distribution (lane `pa`, events file `~/.cache/semio/native-fallback/u/x/pa.jsonl`, window 08:02:37 to 10:43 CET, `G/stats.py`)

Wall time: 2 h 41 min for the whole attempt (many restarts: source errors, tempfail, the offload fix below). Individual completed builds: see section 2.

| Quantity | Count |
|---|---|
| unit lookups served from the machine-local cache (`hit`) | 21 584 |
| fleet remote cache hits (`remote-hit`) | 43 |
| compiled (`miss` = publish) | 2 196 |
| ... offloaded to a fleet machine | 488 (22 %) |
| ... compiled locally | 1 708 (build scripts, proc macros and wasip2 units declined before the fix, see section 4) |
| `failed` (compiler failures, mostly tempfail and the two source errors) | 211 |
| `slot-wait` events | 2 820 |

Offloaded rustc units per worker: semio-g1-m10 101, Uelis-Mac-mini 78, Uelis-Mac-Mini-5 68, semio-g1-m13 67, Uelis-Mac-mini-8 60, ueli-workstation-mac-mini-m4-16gb-256gb-08-lan 30, Uelis-Mini-4 26, Uelis-Mac-mini-7 19, semio-g1-m17 18, Uelis-Mini-6 12, semio-g1-m16 6, other 3.

Fleet utilisation (`🗑️generated/fleet-monitor.jsonl`, 129 samples, `G/fleet.py`): average 4.2 busy workers of 22, average 49.6 cores used of 174 reported, peak 60.8. This is not saturation: the fleet had 12 to 15 free workers throughout. Reasons: (a) until 10:25 every `wasm32-wasip2` unit was declined for offload (section 4), (b) g1-server itself was at load 80 to 150 (other agents), so local rustc ran niced at 3 % cpu for tens of minutes (units of the passes waited up to 26 min), (c) only 4 to 8 cargo processes of mine in parallel.

## 4. Fixes at the root

1. `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🧱️actions/🟦️.ts`, `flag()` case `-Z`: the allow-list refused `-Z share-generics=yes`, the flag that `.cargo/config.toml` `[target.wasm32-wasip2]` sets. Every wasip2 unit (all 28 component passes, ~2/3 of this build) was declined with `offload-declined.json: worker-policy ... -Z share-generics=yes` and compiled locally. Added `share-generics=(?:yes|no)` to the regex. Test: `🧱️actions/🧪️tests/🟦️.ts` `good` now carries `-Z share-generics=yes` and `-Zshare-generics=no`; the existing refusal `-Z share-generics=y` still holds; `bun test ./🧪️tests/🟦️.ts`: 10 pass, 205 expects. Live evidence: after the new wrapper was sealed, the first wasip2 miss of the restart was offloaded to `semio-g1-m17` and finished. Needs promotion for workers that run an older sealed policy.
2. `🧰️framework/🔨️modules/🔲️pixels/🎞️codecs/📦️packages/🦀️rust/🦀️.rs`: the pixels monolith `#[path]`-includes `🖼️image/📥️decode` and `📸️jpeg/📥️decode`, which import the sibling crates `semio_framework_pixels_raster/_png/_jpeg` that the monolith does not depend on (E0432/E0433 in every wasm build). Added `extern crate self as semio_framework_pixels_raster;` (and `_png`, `_jpeg`) and the re-export of `JpegDecodeError/Input/Job` at the crate root.
3. `🌎️hub/Cargo.lock`: missing dependency entry `semio-framework-actor` (`cannot update the lock file ... --locked`); written by `cargo metadata --offline` (the diff is 2 lines now, another agent edits the same files; the root `Cargo.lock` has the same kind of one-line drift). The 26 extension workspace locks are stale too and are rewritten by cargo without `--locked`.
4. Harness faults of mine, fixed: zsh does not word-split `$W` (first four builds exited with `no such command`); `$?` after a pipe reported tee's status (hub/puzzle looked finished while failed, now `pipefail`); retries loop forever on source errors (now skipped).

## 5. Second run (cache)

Lane `pb`, fresh target directories, `cargo build --release --bin semio-native-transpile` (the same build that took 113 s on its warm retry): in progress at report time, after 13 minutes under load 80+: 54 `hit`, 7 `miss` (all 7 offloaded: m8 2, Mac-mini 2, workstation-08 1, m10 1, Mac-Mini-5 1, so no local compiles), 51 manifest publishes. The slow part is not compiling, it is per-unit admission and cargo start-up (a cargo that resolves the 46-package hub workspace needs 8 to 10 minutes before the first unit under this load). A meaningful "second run is mostly hits" number for the whole play closure is therefore not available: lane `pa` already shows hits 21 584 against 2 196 compiles (91 % of lookups), but that mixes the first and later attempts of the same builds. The honest second-run claim is the transpile one above.

## 6. Blocker: `🔐️scene-read/🦀️.rs` does not exist

`🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🗄️store-and-geometry/🦀️.rs:5` declares `#[path = "../🔐️scene-read/🦀️.rs"] mod original_pack_read;` and `🖍️drawing/🦀️.rs:45` (test only) `🔐️scene-read/🗄️table/🦀️.rs`. Both files are absent from the worktree, `HEAD`, the three frozen checkouts under `~/.l/3f08/c/*`, the ticket folders and the git object database as far as `git log -S` reaches (the symbols appear only in the commits `95907161be5` (775) and `a4148354808` (776), together with the reference). The module defines `DrawingPackRead`, `DrawingReadState`, `DrawingReadStep`, `DrawingTextRead`, `DrawingTextSource`, `DrawingTextDecimal`, `DrawingTextTransfer`, `DrawingTextTransferOutput`, `TextSceneView`, `RectangleStroke`, `RectangleView`, `RECTANGLE_PROJECTION_MAX_BYTES`, `encode_rectangle_projection`, `decode_rectangle_projection` and `rectangle_view`, used by `🌉️json-bridge`, `flow_extension_sdk` and the draw extension (`✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/📡️text/...`). It is a retained-effect state machine (admit/step/take/close demands) over private fields of `DrawingStore`; I did not invent it. Error: `error: couldn't find file ... store-and-geometry/../🔐️scene-read/🦀️.rs` then `could not compile semio-os-flow-drawing`.

Effects: flow engine wasm, puzzle engine wasm, passes 1 to 9 and every other pass that links the flow SDK cannot compile; vite stops at the missing puzzle package. The stale October flow bindings in `🎁️browser-package/🕸️bindings` (git-ignored) were copied into the products flow path only to see how far vite gets; they are not a build output and must be removed with the next real flow publication (`.cache/b/p/m/browser/release/flow`).

Fastest way to a dist: whoever owns the flow drawing split restores or writes that module; then run, in this order, `G/cargo-run.sh` for flow and puzzle (cached except the drawing closure), `bun G/engines.ts G flow,puzzle`, the 27 passes (`G/passes.sh`, `PASS_PAR=4`), `bun G/modules.ts G`, `G/vite.sh`, then `publishPlayPages(dist/site, dist/pages, host)` from `🔨️modules/📦️site/📄pages/🟦️.ts`.

## 7. Where things stand on the machine

- Still running in the background (logs in `G/logs/*.log`): hub pass (`cargo-run.sh hub`), passes 10 to 13 via `G/passes2.sh`, the second transpile build. Stop with `pkill -f play-native/cargo-run.sh; pkill -f play-native/chain.ts`. The mount `G/m` stays attached (`hdiutil detach G/m` when done).
- Published into the products store (outside the ticket): the three engine packages under `.cache/b/p/m/browser/release/wasm-packages/` and the stale flow stand-in under `.../flow`.
- Files edited in the tree: `🧱️actions/🟦️.ts`, `🧱️actions/🧪️tests/🟦️.ts`, `🎞️codecs/📦️packages/🦀️rust/🦀️.rs`, `🌎️hub/Cargo.lock` (and extension `Cargo.lock` rewrites by cargo).
- Ticket inputs kept in G: `chain.ts`, `cargo-run.sh`, `engines.ts`, `modules.ts`, `plan.ts`, `passes.sh`, `passes2.sh`, `passes.list`, `stats.py`, `fleet.py`, `vite.sh`, `st.sh`. Outputs (`logs/`, `m/`, `cs.sparseimage`, `pkg/`, `vite-out/`) are tool output and are to be deleted with the folder when the ticket closes.
