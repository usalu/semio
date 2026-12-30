# Canvas in release engine Wasm

All four named browser component crates have an authored Cargo path dependency closure reaching `semio-framework-canvas`. Representative paths, from their `Cargo.toml` files, are:

- Surface: `semio-framework-surface-component` → `semio-framework-surface` → `semio-framework-surface-paint` → `semio-framework-surface-paint-model` → `semio-framework-canvas` (`🧰️framework/🔨️modules/🗺️surface`).
- Editor: `semio-framework-editor-component` → `semio-framework-editor` → `semio-framework-canvas` (`🧰️framework/🔨️modules/✍️editor`).
- NodeGraph: `semio-os-node-graph-component` → `semio-os-node-graph` → `semio-framework-canvas` directly (`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph`).
- Flow: `semio-os-flow-component` → `semio-os-flow-wasm` → `semio-os-flow-wasm-domain` → `semio-os-flow-host-core` → `semio-os-flow-host-node-facts` → `semio-os-infinite-board-dag-model` → `semio-framework-canvas` (`🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow`).

These are manifest closures, not proof that every compiled code path exercises the defect or that any existing published binary includes a fix. Changes to Canvas require fresh source-owned release Wasm and appropriate runtime checks before relying on those binaries.

The observed six Surface browser geometry checks ran during the root release renderer batch `SEMIO_BUILD_MODE=release repo ./📜️script.ts dev browser-tools surface editor graph`, captured in `🗑️generated/jack-release-renderer-tools.log`. The Bun test file was `🧰️framework/🔨️modules/🗺️surface/🧪️tests/🕸️browser/🟦️.ts`: 6 pass, 0 fail, 782 assertions. The same batch subsequently failed during Editor preparation on a missing host-capacity export, so those six passes do not constitute a successful complete batch or a check of the newly reported UTF-8 trap. The retained log does not identify a Repo run ID for that direct launcher.
