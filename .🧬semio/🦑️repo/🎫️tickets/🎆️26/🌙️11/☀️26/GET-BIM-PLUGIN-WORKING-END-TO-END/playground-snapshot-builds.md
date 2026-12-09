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

## Follow-up (coordinator steps)
1. Typecheck through `repo typecheck --local` (log `🗑️generated/snapshot-typecheck.log`): the compiler selected the four project files and was admitted, but the generated-input owner `@semio-tech/framework-actor-rs:typegen` failed on a repo-internal refusal ("Uncaptured implementation require refused ... repository-tooling/provider ... required by process/providers"), so no type verdict exists. The files do transpile (`bun build --no-bundle`). Pending the repo-infra fix; rerun with absolute paths.
2. Browser wasm renderer (`ensureWgpuRenderer`): not changed. The digest-keyed publication is only readable through the owned source-cut lane (cut-owned verification and the received-cut server); the live lane's consumers read the unkeyed directory, so building it from the run source would either fail its freshness check or need a copy into the unkeyed product. It needs the cut lane to accept a run source; left as the one open route.
3. Native relaunch (BIM, `repo ./📜️script.ts dev playground bim native prototype`, env SEMIO_DEFAULT_EXAMPLE=house SEMIO_RUNTIME_DIAGNOSTICS=1 SEMIO_LOCKED_LOCALE=en SEMIO_LANGUAGE=en):
   - attempt 1 (`dec6-native-desktop-2-attempt1.log`): the snapshot was captured ("run source ... digest 0945c3ae...") and no snapshot-retry loop appeared. It stopped on a peer edit: crate semio-os-vcs exceeded its 256 KiB source boundary by 314 bytes; the peer reverted it.
   - `dec6-native-desktop-2.log`: peer's half-registered crate `🌿️vcs/🚚️owned-apply` ("Cargo workspace escapes repository").
   - `dec6-native-desktop-3.log`: duplicate member `🌿️vcs/📚️history-page-stack` in the root Cargo.toml. I removed the stray second entry (line 133 area) from the root `Cargo.toml`.
   - `dec6-native-desktop-4.log`: running, queued on capacity (memory spare negative). House acceptance not reached yet; no census recorded.

## Attempt 4 status (2026-12-06)

- `dec6-native-desktop-4.log`: run source captured (digest aef835937da0...), then queued by the capacity warden for 700+ s (negative spare, swapping). No compile outcome and no House census yet.
- Typecheck still blocked by the repo-internal typegen refusal; wasm renderer (`ensureWgpuRenderer`) not converted.

## Wasm renderer lane accepts a run source (2026-12-06)

- `withHeldRunSourceCutV1` (`🛠️dev/📸️cut/🟦️.ts`) adopts a held run source as the owned digest-keyed cut by reusing the retained-digest capture path (holds the snapshot, verifies entries and digest, refuses a root mismatch).
- `ensureRunSourceWgpuRendererV1` (`🎮️playground/🟦️.ts`) composes it with `ensurePreparedWgpuRendererV1`: build/validate under the snapshot digest-keyed publication.
- Not yet wired into the live `ensureWgpuRenderer` callers: the live server reads the unkeyed publication and only the cut-received server (`runWithPreparedCutV1`) reads the keyed one, so switching the live callers needs the received-cut handoff. Untested at runtime (host capacity queue; typecheck waits on a foreign broken edit by g1-m06).
