# Direct component staging inputs (no Nx plugin build)

## How the Nx `@semio-tech/framework-os-dev:plugin stdio-pdf-1-7` route builds
- Catalog row `stdio-pdf-1-7` (`✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🎠️playgrounds.json`): pluginId `stdio-pdf`, cratePath `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️component/📦️packages/🦀️rust`.
- Component pass (`🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts`, `componentOwnerPreparationArgumentsV1`): `cargo build --manifest-path <hub Cargo.toml> --profile prototype --target wasm32-wasip2 -p <component package>...`. No features and no RUSTFLAGS from the driver; flags come from `.cargo/config.toml` (`[target.wasm32-wasip2]`, `-Z threads=0`) through the repo cargo gate.
- The components are the ones the committed descriptor declares: `semio-hub-stdio-pdf-1-4`, `-1-7-editors`, `-1-7-viewers` (packages `<id>-component`, output `<id with _>_component.wasm`).
- Descriptor pair: the native emitter output is the committed pair in `🌎️hub/…/📘️pdf/🧩️component/{🔣️.json,🛂️.descriptor.semio}`, verified by `repo cargo -- test --manifest-path 🌎️hub/Cargo.toml -p semio-hub-stdio-pdf --test committed_descriptor` (regenerate command named in that test: `repo run workspace:components -- describe stdio-pdf --profile prototype`).
- Earlier ticket route that worked: `rebuild-pdf-wasm.ts` + `pdf-wasm-build.ts` (same cargo pass), see `staged-e2e-route.md`.

## Direct reproduction
- Script: `direct-wasm-build.sh` (ticket root). Output: `🗑️generated/direct/wasm-build.log`.
- Descriptor pair copied from the committed pair to `🗑️generated/direct/described/`.

## Result (01:45): wasm build blocked, descriptor input ready
- Every `repo cargo` invocation from this agent fails with `[implementation] The partition pin this command inherited is gone ... (reference 75353ad1)` about 60-70 s after start, in the kernel phase (`door.script`). Reproduced with the real build, with `repo capacity run --memory=3584 -- ...`, after `SEMIO_REPO_SEAL=promote` (each promote prints "Sealed snapshot ... (promoted)" and exits; the next run used the fresh seal and still failed) and with the trivial `repo cargo --store=shared --configuration=prototype --lang=en -- --version`. `check-7.log` shows the same failure for a peer at 00:13. `repo run-many` of a peer runs through the same door and works, so it is the cargo kernel's pin hand-over (`🏛️sealed/📍️establish/🟦️.ts` `resolvePartitionPinV1`: token no longer held, digest not restorable -> `pinLost`), not memory.
- Before that, admission alone cost 45 min (peer `run-many` held 3.8 GB; the host sat at -4 GB spare), and the pin expires if the command is queued that long, so wrap with `repo capacity run --memory=3584 --` only once the host is calm.
- No retained `*_component.wasm` exists anywhere under `.cache` (only transpiled `.core*.wasm`), so the wasm cannot be copied from a cache.
- Described pair: `🗑️generated/direct/described/` is a byte copy of the committed pair (Dec 3 22:18). Freshness vs sources is unproven until staging (its describe() probe compares each component to the descriptor) or `committed_descriptor` runs.
- Once `repo cargo` works: `sh "$T/direct-wasm-build.sh"`, then copy `<CARGO_TARGET_DIR>/wasm32-wasip2/prototype/semio_hub_stdio_pdf_{1_4,1_7_editors,1_7_viewers}_component.wasm` into `🗑️generated/direct/wasm/` (the lane is collectable after the command ends; copy at once), then stage with `repo tools exec --light bun -- "$T/stage-pdf-component.ts" "$T/🗑️generated/direct/wasm" "$T/🗑️generated/direct/transpile-check" "$T/🗑️generated/direct/described"`.
