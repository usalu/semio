# 🚀️ From green Rust to a running Flow (23 Dec 2026)

Read from code by an audit, not yet run. Host channel is **27** (`🔖️channel-version/📌️pin/🔣️.json`); all ten Flow descriptors record 25.

1. `repo run workspace:components -- describe flow --profile prototype`
2. `repo run workspace:components -- describe flow-extension-bim flow-extension-brep flow-extension-dictionary flow-extension-draw flow-extension-list flow-extension-logic flow-extension-math flow-extension-primitive flow-extension-text --profile prototype`
3. In `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry`: `repo ./📜️script.ts generate`. Stale plugins of others are left out silently; the `check` target refuses while any are stale.
4. Launch entry `flow-react` (port 6016): `repo ./📜️script.ts dev playground flow react prototype`. `--serve-existing` skips the build. `SEMIO_DEV_STALE_COMPONENT_POLICY=serve` turns stale-source refusals into warnings.
5. `flow-acceptance.ts http://localhost:6016`, `canvas-layout-check.ts`.

The plugin component is the crate in `🌎️hub/🧩️compositions/🌊️flow/🧩️component/📦️packages/🦀️rust`; extensions are `🧩️extensions/<name>/🧩️component/📦️packages/🦀️rust`. All compile for `wasm32-wasip2`; the target is installed.
