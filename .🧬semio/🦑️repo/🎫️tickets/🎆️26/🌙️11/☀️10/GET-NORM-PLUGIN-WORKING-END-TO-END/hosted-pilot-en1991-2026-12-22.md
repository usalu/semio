# Pilot: EN 1991 served, five features, en and de

## Shape

Play dev server (prototype profile), scope `en1991`, one component `norm-eurocode` (`semio-hub-norm-eurocode-component`; it also holds EN 1990, EN 1997, EN 1998, so all four must compile for wasm32; excluding them would need manifest edits). Every step is a direct script through the ticket's `native-exec.ts`, so nothing plans the project graph. No Hub.

`SEMIO_TECH_PLAY_SCOPE=en1991` is a valid scope (`playScopeTargets` takes a variant name).

## Commands (from the repo root)

```sh
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END"
F="$PWD/🧰️framework"; O="$F/🛍️products/💻️os/🔨️modules"
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_COMPILER_PARALLELISM=1 SEMIO_BUILD_MODE=prototype
x(){ m=$1; shift; repo capacity run --memory=$m --cpu=1 -- repo "$T/native-exec.ts" "$@"; }

# 1 font tool (host binary pack-typst-font-assets, one dependency typst-assets)
x 1700 "$F/🔨️modules/🖼️canvas/🔤️fonts/📦️packages/🦀️rust" ./📜️script.ts build
# 2 fonts, browser support
x 1700 "$O/♾️infinite/📦️packages/🦀️rust" ./📜️script.ts fonts
x 2048 "$O/🔌️plugin/📦️packages/🟦️typescript" ./📜️script.ts support
# 3 renderer engines (wasm32: semio-framework-surface, -editor, -os-node-graph)
x 3072 "$F/🔨️modules/🗺️surface/📦️packages/🦀️rust" ./📜️script.ts wasm
x 3072 "$F/🔨️modules/✍️editor/📦️packages/🦀️rust" ./📜️script.ts wasm
x 3072 "$O/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/📦️packages/🦀️rust" ./📜️script.ts wasm
# 4 the component (wasm32), one run
x 6144 "$T" ./build-play-components.ts build norm-eurocode
# 5 session, prepare, activate
x 2048 "$O/🔌️plugin/📇️registry" ./📜️script.ts session en1991
x 2048 "$O/🧑‍💻dev/📦️packages/🟦️typescript" ./📜️script.ts prepare en1991 react prototype
x 2048 "$O/🧑‍💻dev/📦️packages/🟦️typescript" ./📜️script.ts activate en1991 react prototype
# 6 serve (long running, own terminal)
SEMIO_TECH_PLAY_SCOPE=en1991 SEMIO_TECH_PLAY_PORT=6036 SEMIO_PLUGIN_CATALOG="$PWD/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated" repo "$T/serve-play-native.ts"
# 7 the route, both languages
BUN=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
PLAYWRIGHT_BASE_URL=http://127.0.0.1:6036/ NORM_ROUTE_IDS=en1991 PLAYWRIGHT_BROWSERS_PATH="$PWD/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright" \
  repo capacity run --memory=2048 --cpu=1 -- "$BUN" test "./✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/🟦️features.ts"
```

Step 7 runs only the `en1991` served test (the other 14 are skipped by `NORM_ROUTE_IDS`) plus the static tests.

## What was verified

- All script and ticket files named exist. Argument shapes were read from source: `build-play-components.ts build norm-eurocode`, `session <variant>`, `prepare|activate <variant> react prototype`, the `fonts`, `support`, `wasm` routes.
- `--help` is not possible for the session and serve scripts (they refuse without a parent invocation, which `native-exec.ts` provides). No step has a dry run.
- Not verified: whether fonts, support or the Play dev server need further artifacts (puzzle and flow wasm are the candidates). `prepare` and the Vite server name what is missing.
- No engine wasm and no prototype component exists on this machine now, so every step is cold.

## Cache, memory, disk

- The norm check does not warm the component build: check writes host metadata, the component is a wasm32 code build. At most build scripts and proc macros are shared, not measured.
- Memory: the grants above are estimates. Ticket records: large component link about 5.8 GB (materials), wasm-opt stage 4.1 GB. Only step 1 is claimed to fit 1.7 GB.
- Disk: 21 GiB free, soft watermark 25 GiB. wasm32 objects for engines and component are not measured; expect several GiB.

## Time limit and heap snapshots

- The driver's limits: shell 240 s, picker 75 s, action 20 s; the served test's own limit is 61 min. For the pilot, wrap step 7 in a 30 min stop.
- Heap snapshots concern graph slices only, which this path does not run. If any step falls back to `repo run`: `SEMIO_SLICE_HEAP_SNAPSHOT_MB=3072 SEMIO_SLICE_HEAP_SNAPSHOT_DIR="$T/🗑️generated"`.
- Step logs go to `🗑️generated/hostedA-pilot-<n>-*.log`.

## What the pilot does not prove

Release profile (wasm-opt, LTO), signed module delivery, `build` and `verify` of the published Play pages, a source snapshot (it reads the live tree), the other 14 routes and 4 components, the full grid, the Vite production bundle, the EN 1992 remedy and DIN 18599 occupancy tests.

## Coordinator decision and follow-up

- After step 1, steps without norm code may run one at a time, grants at most 3,000 MB, only with at least 17 GiB free. Component, session, prepare, activate and route test wait for the coordinator's call (EN 1990, 1997, 1998 Rust checks).
- `hosted-pilot-shared-steps.sh` queues fonts (1,000 MB) and support (1,700 MB) behind step 1. Engines wait for the offload measurement of `afda27605090982ad` (not found in the ticket yet).
- Puzzle and flow wasm: not needed for scope `en1991` (read, not run). With a scope set the Play config uses the `renderer` engine facet, which drops puzzle; `@semio-tech/puzzle-2d` is aliased to a stub; flow is selected only for the variant `flow`.
- Reuse in the final acceptance: it builds the release profile, the pilot builds prototype. Engine packages are published per mode and Cargo units differ per profile, so the pilot's engine build is not reused there. Engines (`wasm32-unknown-unknown`) also share no compiled units with the component (`wasm32-wasip2`). Whether host units (build scripts, proc macros) are reused is not measured.

## Release engines in the pilot (read, not run)

- The Play dev server has no option for release engines alone. One Vite mode (`SEMIO_BUILD_MODE`) selects both the engine packages and the component module root (`🏗️builder/🌐️vite/🟦️.ts`).
- Its activation layer is prototype only: `readPlayActivation` reads prototype lane receipts and rejects other profiles. So a release dev server is not a supported pilot either.
- Release pages come from `📦️site` `build`, which takes no scope and builds all five components. `bundle` honours `SEMIO_TECH_PLAY_SCOPE` and `SEMIO_BUILD_MODE`, but I saw no scoped step that publishes component modules with it.
- Release memory on record: `norm-eurocode` linked; its native transpiler was estimated at 5,193 MB plus a 2,457 MB host margin. Its `wasm-opt` peak is not on record here (Materials passed 9,800 MiB). Bundle memory: unknown.
