# Guest blob port and load trigger (package P2, preparation)

`M` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `H` = `M/🔌️plugin/🌐host`, `R` = `M/📺️renderer/🧑‍🎨engine`. Read by source only, no Rust build. Edits 3 to 5 below are applied (second pass); edits 1, 2 and the raster edits are not.

## Three answers

**1. How does a retained command get a host for its instance?** It does not, today. `ArtifactCommandWork::step` receives inputs and a `StepContext` (`M/🔌️plugin/🧵️retained-command/🔖️checkpoint-and-work-contract/🦀️.rs:161-199`). Two special cases carry a `RetainedOriginalHost`: reserved picker jobs (`M/🔌️plugin/🧵️instance/📨️dispatch/📥️staging/🎟️producers/🦀️.rs:103`) and tools that declare a document-original read (`…/⌨️typed-command/🦀️.rs:176`). The instance id is in the inputs (`AppOperationContext::app_instance_id`, `…/👁️view/🪪️operation-contexts/🦀️.rs:9`) and `host_for_instance` exists (`M/🔌️plugin/⚛️reactor/⏲️tasks/🔗️extension-continuation/🦀️.rs:13`), but the `semio_plugin` facade does not re-export it. One `pub use` closes the gap. The work is `Send`, `Host` is not: build a `Host` inside `step`, keep only the `SharedRequestReceiver`.

**2. Are blob effects raised outside a command exchange served natively?** No. `settle_guest_blobs` has two callers: `exchange` and `deliver_extension_completion` (`R/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/🦀️.rs:123-127, 666-668`). Surface render (`:599`), document-backbone binding (`:532`) and backbone receive (`:578`, the remote-edit path) return the effects to callers that ignore `Effect::Blob*`. A guest waiting on such a request waits for ever, and a cancel waits with it.
Second defect on the same path: `settle_guest_blobs` sends **all** completions of a turn in one call (`:151`), but the kernel admits exactly one event per request (`R/🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime/🧮️kernel-core/🦀️.rs:514-517`). A turn with two blob effects fails with "only one bounded … event is admitted".
The React host serves them on every routed turn (`R/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/🟦️.ts:416`, completion in `🧩️module-loader/🟦️.ts`, `createGuestBlobServer`). Effects are routed after a settle pass ends, not per turn, so latency is one pass.

**3. Does the store actor mount folder blobs so a guest can read them?** Yes, for folder bindings: `M/🏪️store/🔄️sync/🖥️native/🎭️actor/🎬️actor-construction-drive-and-commands/🦀️.rs:29-31` calls `blob_folder::mount(<folder>/.semio/blobs)`; `guest_read` searches staging then mounted folders (`🧰️framework/🔨️modules/📁️filesystem/🫙️blob-folder/🦀️.rs:301-308`). Same process only; hub-only documents mount nothing. In the browser a load reads only the IndexedDB store (`guest-blob-effect.ts:29`), which nothing fills from a folder: reopening on another machine or profile stays pending until P3.

## Also found

- `blob_load_retained_inert_funded`, named in the plan as the twin to copy, **does not exist**, nor do `Host::scoped_instance` and `Host::cancel_retained_step`. `M/🔌️plugin/🗃️document/📦️blob-owners.rs` and `H/📮️requests/🎯️cancel-exact/🦀️.rs` are mounted by no manifest or module: unfinished drafts, not a route.
- The real precedent is layout's staged upload inside a command work: `✏️s/🔌️plugins/📏️layout/…/✏️editor/🎞️reserved-import-job/📡️upload-round.rs`.
- `RequestRegistry::request_retained` (`H/📮️requests/🦀️.rs:301`) already mints a `Send` receiver for any effect, and `Event::Completed` already reaches it (`M/🔌️plugin/⚛️reactor/🔄️turn/📥️receiving/🦀️.rs:71, 84`).
- A load trigger exists: `ArtifactApp::pending_effects` (`…/🧩️app/🎛️artifact-app-trait/🦀️.rs:626`), which may return `Effect::DispatchAction` (flow does this). It is armed on surface mount, hide, window render and archive load (`⚛️reactor/🏃️runtime/🧰️ops/🖥️surface-render/🦀️.rs:41, 78, 122, 323`, `📄️document/🦀️.rs:198`). A remote edit dirties the document surfaces (`⚛️reactor/🔄️turn/📨️event-dispatch/🦀️.rs:129-141`), and the re-render arms it. It needs a mounted window. The plan's "no hook" is wrong; no framework trigger has to be built.

## Design

No channel version change, no change to `.wit`, no rebuild of other guests.

- `H/🫙️blob-port/🦀️.rs` (new): `Host::blob_write_retained` / `blob_load_retained`; `BlobTransfer` (`send` → `settle` → `reply` → `close`, all under the caller's grant); `BlobDemand` (one load per document revision, `retry` after cancel).
- A command work: computes, `send`s one blob, answers `Pending` while waiting and `Progress` per finished tile. Cancel = `close`, which gives a pending request up at once (`abandon_blob_request`). No `AsyncTask`, no second command.
- **One request in flight per work natively.** With a window above 1 the guest has turns with nothing new to ask, and the native kernel spins empty turns until its quiet limit. The React host would take a window; decide after measuring.
- Trigger (raster, round 2): `pending_effects` compares missing tiles of `doc.snapshot` with a `BlobDemand` kept in the instance operation owner and dispatches a hidden `loadImageTiles` command; that command's work loads with `BlobTransfer`, fills the resident tile store through `step_with_instance_owner`, and dirties the UI.

## Applied (native crates, claimed and released)

- `…/🧳️wasm-program-exchange/🦀️.rs`: `settle_guest_blobs` sends one completion per kernel request (the "two effects in one turn" bug); document-backbone binding, backbone receive and surface render now settle their turns.
- `…/🏊️kernel-pool/🔄️exchange-and-turn-settling/🦀️.rs`: `waits_on_host_blob` skips empty continuations while a blob reply is owed (unit test in the file).
- `…/📬️kernel-replay-client/🦀️.rs`: `KernelClient::scripted(queue)` under `testkit`, so a test answers the requests itself.
- Program exchange `Cargo.toml`: dev-dependency on the kernel pool with `testkit`.
- Test: `R/🧱️elements/🌉️ProgramBridge/🧪️tests/🫙️wgpu-guest-blob-doors/` (Rust, fixture, TypeScript): completion with two effects, remote edit, binding, surface render.

## The two native risks, traced

**Progress and cancel:** real and not blob-specific. Fixed afterwards in the native crates; cause, fix and limits are in `notes-native-progress-cancel-2026-12-23.md`. That fix also moved the blob host into the kernel pool (`serve_guest_blob`), which the program exchange now calls.

**Instance close while a reply is owed: real, in guest code, fixed in the new files.** The reactor sweeps an instance's requests only after its app retired (`⚛️reactor/🔄️turn/🏁️close-step/🦀️.rs:25-27`), and a completion for a closing instance is discarded (`receiving/🦀️.rs`, `completion_key` is `None`). A job waiting for its reply during close would hold it for ever. `BlobTransfer::close` now abandons the request (`📮️requests/🫙️abandon/🦀️.rs`), which also covers cancel. Not reproduced by a test on a real reactor.

## New files, mounted by nothing

- `H/🫙️blob-port/🦀️.rs`, `🧪️tests/{🦀️.rs,🟦️.ts,🧫️fixtures/🔣️.json}`
- `H/📮️requests/🫙️abandon/🦀️.rs`
- `X/✏️editor/🫙️image-tiles/{🦀️.rs,⚙️job,🏭️factory,🔔️trigger}`, `📦️packages/🦀️rust/Cargo.toml`, `🧪️tests/{🦀️.rs,🟦️.ts,🧫️fixtures/🔣️.json}`
- `X/✏️editor/🎮️commands/{🫙️store-image-tiles,🫙️load-image-tiles}/🦀️.rs`

## Edits still to apply, framework (when the coordinator says)

1. `H/🦀️.rs`, after `pub use body::BodyReader;`:
```rust
#[path = "🫙️blob-port/🦀️.rs"]
pub mod blob_port;
```
2. `H/📮️requests/🦀️.rs`, beside `mod retained;` (needed by edit 1):
```rust
#[path = "🫙️abandon/🦀️.rs"]
mod abandon;
```
3. `M/🔌️plugin/🪝️mounts/⚛️wp4-reactor/🦀️.rs`, inside `pub mod reactor`:
```rust
    pub use semio_plugin_reactor_tasks::tasks_extension_continuation::host_for_instance;
```

## Edits to apply, raster (`E` = `X/✏️editor`)

1. Raster `Cargo.toml`: workspace member `🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫙️image-tiles/📦️packages/🦀️rust`, a `[workspace.dependencies.semio-s-artifact-raster-raster-editor-image-tiles]` entry with that path, and the crate in `📋️build-owners.json` plus a `📋️project.json` like its neighbours. Then `repo cargo … update --workspace --offline`.
2. `E/🎮️commands/🦀️.rs`: in the `commands` module
```rust
    #[path = "🫙️store-image-tiles/🦀️.rs"]
    pub mod store_image_tiles;
    #[path = "🫙️load-image-tiles/🦀️.rs"]
    pub mod load_image_tiles;
```
   at the **end** of `app_commands!` (row order is the wire ordinal)
```rust
        "storeImageTiles" as "store-image-tiles" => store_image_tiles::StoreImageTiles,
        "loadImageTiles" as "load-image-tiles" => load_image_tiles::LoadImageTiles,
```
   and `use crate::commands::{load_image_tiles, store_image_tiles};`.
3. `E/🔁️action-bridge/🦀️.rs`, beside `deselectPixels`:
```rust
        "storeImageTiles" => RasterCommand::StoreImageTiles(decode(action, plain())?),
        "loadImageTiles" => RasterCommand::LoadImageTiles(decode(action, plain())?),
```
4. `E/🔌️app-assembly/🦀️.rs`: for both ids copy the three `deselectPixels` rows (`:253` `bounded_catalog`, labels "Store Image Tiles" / "Bildkacheln speichern" and "Load Image Tiles" / "Bildkacheln laden"; `:308` `action_describe`; `:349` `action_interactive_job … Migrated`).
5. App crate `Cargo.toml`: depend on the new crate. `E/🖥️app/🦀️.rs`:
```rust
use semio_s_artifact_raster_raster_editor_image_tiles::{load_effect, raster_image_tiles_contract, ImageTilesWork, RasterImageTilesJobFactory, RASTER_IMAGE_TILES_RAW_BYTES};

pub(super) struct RasterImageTilesProofs;
impl RasterImageTilesProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner:EditorApp<RasterPlayApp>,
        owner_file:"✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller:"s.raster.raster@1/*#editor",
        artifact_schema:"raster.document",
        factory:"RasterImageTilesJobFactory",
        factory_type:RasterImageTilesJobFactory<EditorApp<RasterPlayApp>>,
        tools:{"storeImageTiles"=>raster_image_tiles_contract(),"loadImageTiles"=>raster_image_tiles_contract()}
    }
}
```
   (if the macro's `factory_type` rejects generics, add `pub type` beside `RasterGeometryJobFactory` in `🧵️retained-commands`); chain `RasterImageTilesProofs::bounded_first_step_tool_proofs()` in `bounded_first_step_tool_proofs`; in `register_tool_job_factories`
```rust
        registry.register(RasterImageTilesJobFactory::<EditorApp<Self>>::new(&controller_id))?;
```
   in `build_tool_job`, before the `selectPixels` branch:
```rust
        if original.tool_id == "storeImageTiles" {
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, RasterCommand::command_id, RASTER_IMAGE_TILES_RAW_BYTES, RASTER_RETAINED_WORK_ITEMS, false, |_| ImageTilesWork::<false>::default());
        }
        if original.tool_id == "loadImageTiles" {
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, RasterCommand::command_id, RASTER_IMAGE_TILES_RAW_BYTES, RASTER_RETAINED_WORK_ITEMS, false, |_| ImageTilesWork::<true>::default());
        }
```
   and in `impl ArtifactEditor for RasterPlayApp`:
```rust
    fn pending_effects(_owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, doc: &semio_plugin::ArtifactPendingView<'_, RasterSnapshot>, _cfg: &ConfigView<'_, RasterConfig>, _view: Option<&semio_plugin::ViewModel>) -> Vec<semio_plugin::Effect> {
        let operation = doc.render_operation();
        load_effect(operation.app_instance_id, operation.canonical_base_revision, !doc.snapshot.assets.is_empty()).into_iter().collect()
    }
```
6. Raster laws that list every command id may need the two new ids; run them.

The trigger's latch is a `thread_local` keyed by instance. It belongs in a raster instance operation owner once raster has one (round 2).

## The proof

Written, not compiled: `🫙️image-tiles/🧪️tests/🦀️.rs` drives the job against effects answered by the test (write and read back, cancel after two writes, one dispatch for open and for a remote edit). This is the guest code but not a wasm guest. After the edits, in both hosts, by hand: open the emblem example (a load is dispatched and reports missing), run `storeImageTiles`, reopen and see "Loaded N image tile blobs"; change the document from a second window and see one more load; in React cancel a store of a large image. Nothing of this has run in a host.

## Compile and tests

Native crates: see the compile status in `notes-native-progress-cancel-2026-12-23.md`. The framework files of edits 1-3 and the raster files are unmounted and were never compiled: after mounting, compile `semio-plugin-actor-host` (with tests), `semio-plugin`, `semio-s-artifact-raster-raster-editor-image-tiles` and the raster workspace.

TypeScript, run 2026-12-23, 0 fail: `🫙️blob-port` 1 pass, `PluginRuntime/…/guest-blob` 3 pass, `🫙️wgpu-guest-blob-doors` 1 pass, `🫙️image-tiles` 1 pass. None of them is in an Nx target.

## Tiles proof in the frozen copy (`/private/tmp/r3`, cloned from r2)

Edits 1-3 and the raster mounts 1-5 applied there only. Added to the image tile job and trigger: a missed load no longer ends the pass, every root is asked in one pass, retry after 250 ms doubled to 5,000 ms (back to 250 ms when a pass loads more or the revision changed), cancel schedules nothing. Refusals of the job are plain `Fault`s, so the new retained-command job turns them into the command's fault.

| Run | Result |
| --- | --- |
| `check tiles-proof raster-editor-image-tiles raster-editor raster-editor-commands raster-editor-assembly` | rc=0 |
| `test tiles-proof-test raster-editor-image-tiles` | 4 passed, 0 failed (written and read back; cancel in the middle; missed load; trigger per revision with retries) |
| `bun test --timeout 120000` of the TypeScript oracle (live tree) | 1 pass |

Not shown: a `wasm32` build, any host, the app's `pending_effects` on a real render, the `raster-editor` tests, the blob port's own Rust tests, `delay_ms` in the wgpu shell. A second user-started load during a pending retry would start a second retry chain.

**Not the whole switch.** The load derives each image root by encoding the resident pixels. A document that stores tiles has no resident pixels after a bootstrap: the snapshot has to carry the roots and the load has to walk from them. That model change is not written.

**Live tree.** The raster `Cargo.toml` already lists the image-tiles crate as a workspace member while nothing is mounted, so a `--workspace` build of the live raster workspace cannot compile it. The retry version of the image tile files is only in r3 and in `tiles-image-tiles-retry.patch`.

## Proof with the real wasm guest (prepared, not run)

1. A frozen copy that can build and serve the component (the `raster-react-frozen` entry of `.claude/launch.json` expects `/private/tmp/r4/app`), after raster-build's first successful component build there.
2. `python3 tiles-overlay.py <copy>`: mounts, the retry patch, one lock file line. Verified against a fresh clone of r2: the 11 touched paths equal the tested r3.
3. In the copy, the `raster-react-frozen` command (`repo ./📜️script.ts dev playground raster react prototype`, port 6060). It rebuilds the raster component. A locked build may want `repo cargo … update --workspace --offline` for the workspace it uses.
4. `bun 🔬️raster-tiles-check.ts http://localhost:6060`: open Emblem Study (load reports missing), `Store Image Tiles`, the retry loads, reload, loads again. Cancel and a second user are not scripted.
