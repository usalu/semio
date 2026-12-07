# Playground builds from one immutable run source

## Problem
The dev playground compiled Rust (native renderer, custom native host, component models, descriptor emitter, native transpile) with cwd = the live, continuously replicated tree. Every concurrent edit made the input observation report a change ("Retrying the snapshot, attempt N of 120", "Source differs from admitted artifact plan") and restarted the build.

## Design
One helper family, `checkout-snapshot/🎯️run-source` (`RunSourceV1 = {root, origin, digest}`):
- `holdRunSourceV1` proves a managed checkout of the live tree (`requireCheckoutSnapshotRootV1`) and holds it.
- `runSourcePathV1`, `runSourceCargoV1` (gives `sourceRoot` + `liveSourceOrigin`), `runSourceEnvironmentV1` / `runSourceOfEnvironmentV1` (child processes).

Capture, once per build group: `captureComponentRunSourceV1` (driver-stages) prepares the selected component owners and extra Cargo manifests on the live tree, lock-settles them in the snapshot (same Cargo-home/registry custody as the component snapshot), and holds the result. The playground wrapper `withPlaygroundRunSourceV1` first ensures generated inputs, then captures with `retryOnConcurrentEditV1("build")` (only the capture may retry, never the build).

Routes now reading the one source:
- Native lane (`runNativePlayground`): one capture per launch covering all model passes, runtime publication, and the renderer/host. Models, renderer and host therefore share one snapshot and one host/guest contract identity.
- `buildNativeRenderer(..., source)`: manifest rebased into the snapshot, `sourceRoot` + `liveSourceOrigin` passed, contract identity computed from the snapshot. Arguments shared with preparation via `nativeRendererCargoArgumentsV1`.
- Custom host producer: child gets `SEMIO_RUN_SOURCE`; the single funnel `withRepositoryCargoArtifactPlanV1` rebases any producer manifest of that workspace into the snapshot (explicit options and `output` builds are untouched). No per-script change.
- Component models: `buildComponentClosureV1({snapshotSources: source.root})`; the published host/guest contract identity now comes from the root actually built (`ComponentModelPublicationOptionsV1.sourceRoot`).
- Descriptor emitter and native transpile: given `source.root`.
- Browser lanes (boot components, wgpu required refresh, React refresh): `preparePlaygroundModelPassesV1` captures once per group of passes.

## Not covered
The wgpu browser wasm renderer (`ensureWgpuRenderer`/`buildWasmRenderer`) still builds from the live tree unless an owned source cut exists; its publication is keyed by cut digest, so it needs its own change.

## Changed files
- 🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🎯️run-source/🟦️.ts (new)
- .../🎯️run-source/🧪️tests/run-source.test.ts, run-source.json (new)
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/🟦️.ts
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🏗️compiler/🦀️native/📜️script.ts
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🟦️.ts

## Tests
See result below.

`repo test-file .../🎯️run-source/🧪️tests/run-source.test.ts --lang=en`: 3 pass, 0 fail (path/env/cargo-option laws from run-source.json; refusal vectors; a live edit, added file and removed manifest during a simulated build leave the held snapshot bytes, receipt digest and verification unchanged). Edited files syntax-checked with bun transpile; no full typecheck or Rust build was run (memory-bound machine), and the playground itself was not restarted.
