# AACT14 Puzzle activation runbook (read-only research, 2026-12-14)

Scope: what is needed to (a) build the Puzzle component, (b) activate the Puzzle React prototype editors, (c) run the en/de lifecycle suites. Nothing was built, staged or run. Sources cited as `path:line`; paths relative to `/home/deck/semio`.

## 0. Current state (observed now)

- Activation receipts: none. `.cache/b/p/m/browser/prototype/runtime` does not exist.
- Modules: `.cache/b/p/m/browser/prototype/modules` holds only `🧵️shard` and `🪞️vendor`. No `🧩️puzzle` directory.
- Puzzle engine slot `.cache/b/p/m/browser/prototype/wasm-packages/d30e56a055ea2d5bde08382c/` holds `semio_puzzle_bg.wasm` (299,249,966 B, mtime 2026-11-27 09:53), `semio_puzzle.js`, `.d.ts` files. It has NO `.semio-artifact.json`, unlike the other three slots in `wasm-packages/`. The js13 doc says a hand-placed package is refused by the slot's digest check (`T/js-browser-dec13.md`, section "Where the core is read").
- Ticket-local lane `🗑️generated/builder/lane-wasip2/t/wasm32-wasip2/prototype/` exists but contains no `semio_hub_puzzle_component.wasm`.
- Ports 6012, 6013, 6014 (and 6112 to 6114): no listener found by `ss -ltn`.
- Machine (`free -m`, `df -h /home`): 58 GB free on /home, 10.5 GB available RAM, 3.0 of 8.9 GB swap used. `ps` shows other agents' live `repo capacity run --memory=2500`, `cargo test --features testkit` and `rustc` jobs, so the shared memory and cargo slots are contended.
- `repo show project @semio-tech/framework-os-dev` did not return within its 100 s window (exit 1, graph load stalled). Target names below come from the generator sources and project files, not from a graph query.

## 1. Exact target names and dependsOn chains

### 1a. Engine: `@semio-tech/puzzle-plugin:wasm`

- Project: `🌎️hub/🧩️compositions/🧩️puzzle/📦️packages/🦀️rust/📋️project.json`, name `@semio-tech/puzzle-plugin`, target `wasm`, `cache: true`, outputs `{projectRoot}/.🧾️store/wasm.json`, command `repo ./📜️script.ts wasm`. No dependsOn.
- Script: `🌎️hub/🧩️compositions/🧩️puzzle/📦️packages/🦀️rust/📜️script.ts:12-32` (`WasmScript`). It generates `🗿️artifacts/◻️2d/🤖️generated/📇️registry/🦀️.rs` if missing, then calls `buildRepositoryWasmWebV1` with `producer: "browser-module"`, `componentDir: ../../🧩️component/📦️packages/🦀️rust`, `wasmBaseName: "semio_puzzle"`, package `@semio-tech/puzzle-wasm`. It sets `RUST_MIN_STACK=8388608`.
- Cache slot: `.cache/b/p/m/browser/prototype/wasm-packages/<hash>/` (the managed slot for `@semio-tech/puzzle-wasm`; this ticket's notes use `d30e56a055ea2d5bde08382c`).
- Only the puzzle2d playground consumes it: `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🚀️playgrounds.json` (puzzle2d `engines` = `./🌎️hub/🧩️compositions/🧩️puzzle/📦️packages/🦀️rust`; puzzle3d and puzzle5d have `engines: []`).

### 1b. Component: `<project of semio-hub-puzzle-component>:component`

- Cargo crate: `🌎️hub/🧩️compositions/🧩️puzzle/🧩️component/📦️packages/🦀️rust/Cargo.toml` (package `semio-hub-puzzle-component`, `[package.metadata.component] package = "semio:puzzle"`, cdylib only). It has no `📋️project.json`; the target is generated.
- Generator: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧩️component-targets/🟨️.mjs:79-105` (`componentBuildTargets`). Target `component`, `executor: DEFAULT_EXECUTOR`, `cache: true`, `parallelism: false`.
  - dependsOn: `@semio-tech/os-plugin-describe-rs:build`, `@semio-tech/os-plugin-native-transpile-rs:build`, `@semio-tech/framework-plugin-web:support`, `workspace:deps-wasm-opt`.
  - command: `repo <framework-os>/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📜️script.ts component --manifest <Cargo.toml>`.
  - output: store receipt `storeReceiptOutputV1("component")`.
- Project name: expected to be the Cargo package name, `semio-hub-puzzle-component`, so the target is `semio-hub-puzzle-component:component`. NOT verified (see section 4, B9).
- The driver does the Cargo pass (wasm32-wasip2, prototype profile), describe, receipt, jco transpile, wasm-opt, probe and module publication. The lane stores its build in `🗑️generated/builder/lane-wasip2/`, per the p5 doc.

### 1c. Activation: `@semio-tech/framework-os-dev:activate-puzzle{2d,3d,5d}-react-prototype`

- Name: `♻️activation/🎯️target/🟦️.ts:6` returns `@semio-tech/framework-os-dev:activate-${variant}-${renderer}-${profile}`. Dynamic targets: `🟨️.mjs` (`playground-targets`), lines 252-262 (generator for `activate`, `prepare`, `serve`, `dev`).
- `activate-<v>-react-prototype`: `cache: true`, `parallelism: false`, dependsOn `prepare-<v>-react-prototype`, command `repo ./📜️script.ts activate <v> react prototype`.
  - Implementation: `♻️activation/🏃️execution/🟦️.ts` (`ActivationScript`). It opens the playground session, checks the staged closure, refuses stale or incompatible hosts, collects artifacts, publishes the receipt, and prints `Activated <variant> react prototype: N completed components (changed|unchanged)`.
- `prepare-<v>-react-prototype` (`🟨️.mjs:262-266`): cache true, dependsOn:
  - `@semio-tech/plugin-registry:session-<v>` (session target, `🟨️.mjs:117-120`; depends on the catalog generate target),
  - `@semio-tech/framework-plugin-web:support`,
  - `semio-os-infinite:fonts`,
  - renderer engine `wasm` targets (`rendererEngines`),
  - `@semio-tech/puzzle-plugin:wasm` for puzzle2d (the playground `engines` entry, `enginePrerequisites` at `🟨️.mjs:190`),
  - `bootComponents`, which are `<component project>:component` for the runtime closure of the plugin (`🟨️.mjs:153, 218`). For puzzle this is `semio-hub-puzzle-component:component` (name as in 1b).
- So: `activate-puzzle2d-react-prototype` needs the engine wasm and the component. `activate-puzzle3d-` and `activate-puzzle5d-` need only the component.
- `dev-<v>-react-prototype` depends on activate and then serves (`🟨️.mjs:253`). `serve-<v>-react-prototype` depends only on the session, not on activate (`🟨️.mjs:252`).
- Ports (playgrounds.json): puzzle2d react 6012, puzzle3d react 6013, puzzle5d react 6014 (wgpu 6112, 6113, 6114).
- Receipt: `♻️activation/🎯️target` path rule: `developmentRuntimeRoot` (`♻️activation/🟦️.ts:77-81`) = `<products partition>/<protocol.runtime>/<renderer>/<variant>`, with the receipt `activation/🔣️receipt.json` (`ACTIVATION_RECEIPT_FILE`, `♻️activation/🟦️.ts:11`). Expected path: `.cache/b/p/m/browser/prototype/runtime/react/puzzle2d/activation/🔣️receipt.json` (path taken from the p5 doc and the code; the `.cache/b/p/m` prefix is not read in code here).

### 1d. Lifecycle suites: `@semio-tech/framework-os-dev:time-travel`

- Project target: `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📋️project.json`, target `time-travel`, `cache: false`, no dependsOn, command `repo ./📜️script.ts verify time-travel`, `forwardAllArgs: true`, inputs include `externalDependencies: ["playwright"]`.
- Runner: `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧪️time-travel/🟦️.ts`, flags at lines 39-40: `[--serve <url>] [--renderer react|wgpu] [--locales en,de] [--out <dir>] [--scenario <module>] [--universal] [--variant <v>]`.
  - `--scenario` must name an in-repo module that exports `timeTravelScenarioV1` (lines 27-31, 48-49). Without it, `--universal` is needed.
  - If nothing answers at the scenario's `defaultServes`, it starts the catalog variant (`ensureDevServe`, line ~70). `--activated` passes `activated: true` to the serve request (`🚀️boot/🟦️.ts:34-43`).
  - Writes `probe-<renderer>-<stamp>.md`, `.ndjson` and screenshots under `--out`. Publishes the acceptance record `time-travel` (pass only if verdicts pass, no uncaught errors, no hard faults; exit 1 otherwise).
- The three scenario modules (all export `timeTravelScenarioV1`):
  - 2D: `✏️s/🔌️plugins/🧩️puzzle/🧪️tests/⏪️time-travel/🟦️.ts`, 25 steps, `bootWindowPrefix "2d-"`, defaultServes in `DEFAULT_SERVES` (6012 react, 6112 wgpu). It needs the engine wasm for every board boot (`data-board-snapshot-parsed`); step 13 needs the engine rebuilt from current sources (p5 doc).
  - 3D: `✏️s/🔌️plugins/🧩️puzzle/🧪️tests/🧊️3d-lifecycle/🟦️.ts:188-198`, defaultServes `http://127.0.0.1:6013/` and `6113/`, 1 step, fixture `🔣️.json`.
  - 5D: `✏️s/🔌️plugins/🧩️puzzle/🧪️tests/🖐️5d-lifecycle/🟦️.ts:133-137`, defaultServes `http://127.0.0.1:6014/` and `6114/`, 1 step, plan `🔣️.json`.
  - Note: `🖐️5d-lifecycle/🧪️tests/🟦️.ts` is a bun unit test of the scenario object, not the lifecycle run.
- Locales: one run takes `--locales en,de` (fresh browser context per locale, per the 2D header at `⏪️time-travel/🟦️.ts:1-6`). Running each locale separately, as p5 did, also works.

## 2. Commands in order (target form, not yet run)

1. Preflight: `df -h /home` and `free -m`. Check no other cargo or wasm build is running (`ps -eo pid,etimes,args | grep -E 'cargo|rustc|wasm-bindgen'`). Do not start a second build beside a running one.
2. Engine (only for puzzle2d): `repo run @semio-tech/puzzle-plugin:wasm`. Expected: the wasm-bindgen step writes the four files into the `wasm-packages` slot and writes `.🧾️store/wasm.json`. See blocker B2 for memory.
3. Component: `repo run semio-hub-puzzle-component:component` (name to be confirmed, B9). Expected: a store receipt for `component` and the module under `.cache/b/p/m/browser/prototype/modules/🧩️puzzle`. The first Cargo pass is cold (about 1,090 crates, 90 to 120 min per earlier logs). See B3 to B6.
4. Activate:
   - `repo run @semio-tech/framework-os-dev:activate-puzzle2d-react-prototype`
   - `repo run @semio-tech/framework-os-dev:activate-puzzle3d-react-prototype`
   - `repo run @semio-tech/framework-os-dev:activate-puzzle5d-react-prototype`
   Expected final line: `Activated puzzle2d react prototype: N completed components (changed|unchanged)`. Check `.cache/b/p/m/browser/prototype/runtime/react/<variant>/activation/🔣️receipt.json`. Each run reads the LIVE sources (landing pause, `T/landing-pause-dec13.md`, final section), so no source may change during it.
5. Serve (ports 6012, 6013, 6014): `repo run @semio-tech/framework-os-dev:dev-puzzle2d-react-prototype` (and the 3d and 5d variants). Keep them running. Wait for the `data-semio-os-ready` marker (the runner's readiness check; p5 doc).
6. Lifecycle, each locale set `en,de`, one run per suite:
   - `repo run @semio-tech/framework-os-dev:time-travel -- --scenario "✏️s/🔌️plugins/🧩️puzzle/🧪️tests/⏪️time-travel/🟦️.ts" --renderer react --locales en,de --out "<T>/🗑️generated/tt-2d"`
   - same with `--scenario "✏️s/🔌️plugins/🧩️puzzle/🧪️tests/🧊️3d-lifecycle/🟦️.ts"` and `--out "<T>/🗑️generated/tt-3d"`
   - same with `--scenario "✏️s/🔌️plugins/🧩️puzzle/🧪️tests/🖐️5d-lifecycle/🟦️.ts"` and `--out "<T>/🗑️generated/tt-5d"`
   Expected: `probe-react-<stamp>.md` in `--out`, and the acceptance record `time-travel` with `pass` or `fail`. Exit 0 means pass.
   - `<T>` = `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END`.

## 3. What has worked before (from the ticket docs)

- `T/p4-wasm.md`: the Storybook index suite passed 6/6 (`repo test-file .../📚️storybook-index/🧪️tests/🟦️.ts`). This is a bun/vitest test, not Playwright. The three 2D Storybook Playwright tests failed on a host config defect (`useClient` stub), fixed in `/home/deck/semio/.storybook/main.ts`, but not re-verified in a browser. The wasm32-unknown-unknown engine build FAILED at wasm-bindgen with `too many locals` (50,000 limit; a 59,535-local function at index 40007), on 2026-11-25. No later success is recorded in p4.
- `T/p5-live.md`: no component, no activation, no lifecycle run has completed. The last recorded state is run 9 of the wasip2 build, queued at 16:00 with an empty log. The brep-snapshot derive error (higher-ranked lifetime) was hit in run 4 and is not recorded as fixed after that.
- `T/claude-final-verify-dec07.md`: the strongest record. On 2026-12-07 the WASIp2 component passed 20/20 actor-invocation scenarios (all 2D, 3D and 5D editor and viewer lifecycles in en and de, via `verify-current-wasip2.py --inspect-linked-component`), and the browser core passed `verify-current-browser-core.py --inspect-linked-core` (via `claude-browser-bindgen-chain.sh`, shared-lock reduced-memory wasm-bindgen 0.2.129, 124 min compile). This is an inspect harness, NOT the `time-travel` Playwright runner. No doc in this ticket records a green `time-travel` run for 2D, 3D or 5D in en or de.

## 4. Known blockers (file:line evidence)

- B1 Engine chain ties puzzle2d to the wasm build. `🟨️.mjs:190, 266` (`prepare-puzzle2d-react-prototype` depends on `@semio-tech/puzzle-plugin:wasm`). So activate-puzzle2d cannot run until the engine target succeeds. 3D and 5D do not need it (`playgrounds.json`, `engines: []`).
- B2 wasm-bindgen memory. The post-link forecast is `512 + 24 * MiB` (`🏗️native-build/🎟️admission/🛠️post-link/🧬️schema/🔣️.json:12`). For the 167 MiB core this is about 4,520 MB, but the grant is capped at `postLinkMegabytes: 2048` (`🏔️ceiling/🧬️schema/🔣️.json:19`; `Math.min(budget, …)` in `🛠️post-link/🟦️.ts:28-29`). The guard cancels at 5,700 to 8,666 MB (`T/bindgen-memory-dec13.md`, `T/js-browser-dec13.md`). Only a 6,200 MB reservation finished. Proposal in T/bindgen-memory-dec13.md: raise the factor to 38, and the class to at least 7,000 MB (the repo clamp). These are proposals, not applied. Host capacity: 5.2 GB grants queue; 6.1 GB could never be admitted (`T/p5-live.md`).
- B3 Component module can exceed the wasm locals limit. The wasm32-unknown-unknown module failed `too many locals` in bindgen (`T/p4-wasm.md`). The wasip2 module is not yet produced, so this is unverified there. Check with `p4-wasm-locals.py` or `wasm-tools validate` after the link.
- B4 Warden and cargo slots. The memory warden sends SIGTERM to rustc and cargo under swap pressure (`T/p5-live.md` runs 3, 7; `T/claude-final-verify-dec07.md`). Cargo waits on host-wide slot flocks (`T/p4-wasm.md`, `/dev/shm/semio-puzzle-cargo-slots`). Retry with the same command.
- B5 Live sources. `activate-*` reads live sources, and a save during a build makes it refuse (`T/landing-pause-dec13.md`; `T/claude-final-verify-dec07.md`: "9,431 audited paths changed during a 2 h build").
- B6 Disk gate. `T/p5-live.md` cites a 12 GiB free gate on /home for the registered activation route. I did not find that constant in the activation sources read here (`♻️activation/📂️paths/🟦️.ts`). Current /home has 58 GB free, so this is not blocking now.
- B7 Hand-placed engine package is refused. The `d30e…` slot has no `.semio-artifact.json` (section 0). `T/js-browser-dec13.md` says the slot is digest-checked and a manual copy is refused. Let `repo run @semio-tech/puzzle-plugin:wasm` write it instead.
- B8 Editors and the ticket package. `T/js-browser-dec13.md`, section "Do the editor targets take the package the open way?": NO. The activation stages plugin modules under `.cache/b/p/m` with a receipt and a content hash (`♻️activation`, `stagedModuleVerdict`). The ticket-local `browser-linked-13b/package` cannot replace it. The official browser build must run through the targets.
- B9 Unverified: the exact project name for `semio-hub-puzzle-component` (needed for `…:component`), and `repo show project` did not return (graph load over 100 s). Confirm with `repo show targets` when the graph is quiet, or by reading the Cargo package name the graph uses.
- B10 Stale Storybook/browser assumptions. The 2D lifecycle step 13 expects the rebuilt engine (`T/p5-live.md`). The 2D story suites have never been green (`T/p4-wasm.md`).

## 5. Decision for the coordinator

Order is strict: (1) engine `wasm` only if 2D is in scope, with a bindgen grant of at least 6,200 MB and the forecast fix from B2; (2) component `:component` (wasip2, prototype); (3) `activate-puzzle3d` and `activate-puzzle5d` (no engine needed); (4) `activate-puzzle2d`; (5) serve 6012 to 6014; (6) six `time-travel` runs (2D, 3D, 5D times en and de). Stop at the first failing step and record it in the ticket.
