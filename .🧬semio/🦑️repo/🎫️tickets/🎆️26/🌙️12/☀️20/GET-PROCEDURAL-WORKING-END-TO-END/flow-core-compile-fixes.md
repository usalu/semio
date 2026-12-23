# Edits made only to get a green check (flow-core, 2026-12-22)

Compare these when the authors' versions arrive. Paths under `🧰️framework/🛍️products/💻️os/🔨️modules/`.

| File | Edit | Reason |
|---|---|---|
| `🌊️flow/🔗️artifact-nodes/🔁️host/🦀️.rs` | dropped `use semio_framework_value_derive::{FromValue, ToValue};` | E0252: the value crate already re-exports the derive macros |
| `🌊️flow/🔗️artifact-nodes/🎛️controls/🦀️.rs` | same, `FromValue` added to the value import | E0252 |
| `🌊️flow/🗿️artifacts/🌊️flow/🧬️schema/📸️snapshot/🏷️widget-labels-and-io-ports/🦀️.rs` | `port.name` to `port.id` in `cluster_io_layout` | E0609: `IoPortSpec` calls the field `id` |
| `♾️infinite/🎲️board/🔌️ports/➡️directed/🕸️dag/🧭️host/🏠️host-core-impl/🦀️.rs` | `use super::paint_state_and_palette::{node_frame_rows, visible_world_rect};` | E0425 (6): the split moved both functions there. Superseded at 21:31: the author's version arrived with the same import as `use crate::paint_state_and_palette::…` and is kept |
| `🌊️flow/🖥️host/⏱️eval-session/🪆️cluster-levels/🦀️.rs` | first pick taken before the `find` closure in `neuron_at` | `?` inside a closure returning `bool` |
| `🌊️flow/🖥️host/🚦️eval-status/🦀️.rs` (test) | reads the cases with `semio_framework_pack_json` | the crate has no `serde_json` |
| `🌊️flow/🖥️host/⏱️eval-session/🌡️baseline-tick-sync-and-eval-json/🦀️.rs` (test) | `repaint(…, None)` | `repaint` takes `previous_fallback`; the case has no earlier painted text |

## Must be compared before publication

| File | Edit | Reason |
|---|---|---|
| `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🎮️execution/🧠️gpu-context-and-meshes/🦀️.rs` | added the field `scopes: ScopeCompositor` and its default in the constructor | `🫥️scope-compositing` arrived at 22:48, this file was still the 15:35 version without the field |

No module was bridged: `🍃️nodes/🧊️canvas-content` and `🖍️draw/…/🫥️scope-compositing` both arrived before 22:50.
- Written 23:1x: `🖱️ui/🧬️contract/🚚️window-resource/🧊️content-store/🦀️.rs` (declared, not published: no such path in the store checkpoint of 23:04). **The author's file replaces it.** Semantics: TS `SceneContentStore` for verification, requests and limits; `picture()` keeps the previous content per entry name while a place waits (canvas-content's "chunks not yet current").
- Written 23:1x: `🖱️ui/🌳️retained/🌳️tree/🍃️nodes/🧪️tests/🧊️canvas-content/🦀️.rs` (declared test module, absent): drives the store with `🧫️fixtures/🧊️content.json`. **The author's file replaces it.** Neither file has been compiled.
- 23:1x `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/Cargo.toml`: added `[workspace.dependencies.semio-framework-hash]`; the snapshot manifest (23:03) inherits it and calls `semio_framework_hash::sha256_hex`. Component check 165132-000101 stopped on it before compiling. **Must be compared before publication**; locks refreshed in the same step.
- 23:19 the author's `🧊️content-store/🦀️.rs` and canvas-content test arrived and replaced the two files written here; nothing of ours remains to compare in them.
- 23:2x (run 165132-000103), all **to be compared before publication**: `🚚️window-resource/🦀️.rs` restored `mod content_store; pub use content_store::*;` (gone in the 23:13 version); `🔀️reconcile/🦀️.rs` imports `receive_manifest`; `◻️2d/📝️text/🔤️font/🦀️.rs` dropped `pub mod identity;` and `pub mod library;` (declared 23:12, files not arrived, no user). The author's versions replace these.
- 00:05 six manifest-only bridges for raster crates and `🔲️pixels/📤️export`, recorded in `bridged-crates.json` (removal: `bridge-crates.py <root> remove`). BIM 192 is not recorded: its manifest was rewritten at 22:59 and its source is present.
- 00:15 `🔲️pixels/🎛️adjust/🩹️heal/🦀️.rs` written (declared by the adjust crate our components compile; not in the store checkpoint of 00:12): integer twin of the TypeScript `Tone`, `healRadius`, `brushReach`. Not compiled. **To be compared before publication**; the author's file replaces it.
- 00:18 `🎛️adjust/🖌️retouch/🦀️.rs`: imports `brush_reach` and `heal_radius` from `crate::heal` (run 165132-00010800, E0425). **To be compared before publication.**
- 03:12 `📡️replication/🚪️io/💾️binary/📡️wire/🫧️blob/🟦️.ts` written from its Rust twin (imported since 03:04, not published). **To be compared before publication**; the author's file replaces it.
- 03:05 restored our two flow fixes after the 01:29 `core.*` → `primitive.*` replacement (bridge error passthrough; `count` only for variadic outputs).
- 03:15 for the build snapshot: 11 store sync files rolled back before the half-arrived 03:04 blob-transfer change (`rolled-back.json`), `🔌️plugin/💡️inference/🫴️receiving/🦀️.rs` restored from the published git HEAD content (deleted 02:57, still declared). Both are undone by `unbridge.sh apply`.
- 03:55 `🌊️flow/🔗️artifact-nodes` manifest: `gltf` test dependency names its version (the author's workspace entry in the root Cargo.toml is not published yet). **Take the author's version before publication.**
- 04:1x store sync rollback dropped (blob-transfer complete since 03:59). Draw plugin put back before 03:00 (`restore-draw.sh`, pins in `restore-draw.json`) and replication `🔀️transition` before 03:56 (`📥️load` absent); all listed in `rolled-back.json`, undone by `unbridge.sh apply`. 2D-owned draw files are among them: the draw split arrived from another machine.
- 04:12 flow: restored `publish_held_baseline` (lost at 00:45) and `repaint(…, None)` in the baseline test.
- 04:39 all pins and rollbacks dropped (draw by the coordinator; replication and flow editor restored to the newest versions once complete).
- 05:12 `📡️replication/🔗️causal/🔀️transition/📥️load/🦀️.rs`: g1-m21's two-field version (04:19) does not fit g1-m14's 04:40 change of all its neighbours; written after the published TypeScript twin and the companion tests. **Take g1-m14's file when it is published.** The replaced version is in `🗑️generated/retired`.
- 05:1x (coordinator) `📡️replication/🔗️causal/🔀️transition/📥️load/🦀️.rs` written after the TypeScript twin for g1-m14's unpublished five-field `HistoryLoad`; the published two-field head must not be restored. Replaced by g1-m14's file when it appears with those five fields.
- 05:30 (run 165132-0000200, E0432) `📡️spr/🦀️.rs`: removed `decode_history_observed` from the history re-export (g1-m14 imports it, their history crate is not published; no user). The author's files restore it.
- 05:40 (run 165132-0000200, E0432) `🏪️store/🚪️io/📝️text/🦀️.rs`: removed `parse_decoded_document_spr_observed` from the re-export (g1-m14 publishes the lib before its definition; no user). Put back when it arrives.
- 05:49 (run 165132-0000200): flow `🪆️cluster-levels` three `level` methods `pub(crate)`, `get(id)` instead of unstable `id.as_str()` (g1-m22). Their files restore it. (The clipboard preview removed with it is back since 06:2x: the trait method arrived.)
- 06:18 the 05:40 stopgap in `🏪️store/🚪️io/📝️text/🦀️.rs` is taken back: the definition arrived at 05:52; the file is g1-m14's again.
- 06:23 stopgaps whose reason is gone: font `🦀️.rs` back on the author's version (identity and library arrived); plugin `receiving` equals g1-m20's 03:41 publication; `reconcile`, `retouch`, `heal` are published by other machines with exactly our content. `unbridge.sh` no longer touches any of them.
- 07:01 `🧰️framework/📦️packages/🦀️rust/🦀️.rs`: `INFERENCE_MEMBER_TOO_LARGE` added to both re-export lists (g1-m21's gateway and mcp use it through the framework crate). **Take the author's file if it differs.**

## 2D: drawing export manifest (compare before publication)
`✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📤️export/📦️packages/🦀️rust/Cargo.toml` needs `semio-s-artifact-stdio-dwg-snapshot-objects` and `semio-s-artifact-stdio-dwg-snapshot-objects-entities` under `[dependencies]` (both `{ workspace = true }`). Another machine replaced the file at 08:05 on 23 Dec and dropped them; restored live afterwards (newer than capture 9411bbc94af6). Check again before the next capture.
- 08:24 `🔌️plugin/📜️declaration/🛠️tool-machine/🦀️.rs`: `protocol::TransactionRef` replaced by an import from `semio_framework_replication` (the manifest of `semio-plugin-decl-tool-contract` had already gained that crate); compare with the author version before publication.

## Read check before the next capture (08:32 on 23 December)

`stack-a-read-check.py` over 65 crates (brep left out): 73 candidate lines, read by class, no fault found and nothing changed.
- 08:24 entry corrected: the lib name of `semio-framework-replication` is `protocol`; the tool-machine file now has `use protocol::TransactionRef;`. The original line needed no change once the author's manifest of 08:04 was there: put the author's file back before publication.
- 08:37 g1-m21 published `🧊️wgpu/🖍️draw/🔧️pipeline/🎬️execution` (08:10) without `🧱️retained-instance-batches/🦀️.rs`. `until-arrival.py` holds back the module's three lines and the function `encode_prepared_world_batch` (no caller) and restores both files when it arrives. NEVER publish these two files in the held state.

## Stopgap: `ArtifactDocumentPayload` restored (08:42 on 23 December): compare with the author's version before publication

g1-m21 removed the type (06:24, `🔌️plugin/💡️inference/🦀️.rs` and the facade) for the document-pack dependency contract (`inference_document_pack`, `INFERENCE_ARTIFACT_PACK_BYTES`); g1-m20 is migrating the users (grid2d, grid3d, wfc 3d since 08:35). Restored for the users not yet migrated: `🔌️plugin/💡️inference/📄️document-payload/🦀️.rs` (new), `pub mod` in `🧩️extension/🦀️.rs`, one `pub use` in `🔌️plugin/🦀️.rs`. Do not publish these three edits. Take them out once no file uses the type or the author defines it again. The hosts no longer fill the payload under the new contract, so an unmigrated user compiles but is not expected to run.
- 08:46 `🧱️retained-instance-batches` arrived 08:45; until-arrival.py restored both renderer files to the author's version, nothing of ours left there.

- 08:53 `🌊️flow/🖥️host/⏱️eval-session/🪆️cluster-levels/🦀️.rs`: `channels.outputs.get(&**id)` (g1-m18, head of 08:04) does not compile against the local JSON object iterator, which yields `&str`; `get(id)` compiles with either key type. Compare before publication.
- 09:38 g1 batch of 09:32:43 (`🔌️plugin/🗃️document/🗄️document-archive-load/📥️paged-parent.rs`) came without `📥️whole-pack.rs`: `hold-version.py` keeps the last complete version (from capture 4a9cea11f236) live and gives the author version back on arrival. NEVER publish the held file.
- 09:52 flow main window config: `SetAutomationEnabledJson` dropped from the text codec (schema and record lost the field on 23 Dec 03:57); compare before publication.
- 10:31 stdio drawing export `📦️packages/🦀️rust/Cargo.toml`: g1-m18 dropped the two `dwg-snapshot-objects` dependencies again (10:13; before 08:05), restored from capture 96ef48f5a5b4 (green with draw and brep). Look again right before publication. DWG import: `dwg-import-unframed.patch` (g1-m17's framing by content when the header extents are unusable) applied live.

- 10:21 the `ArtifactDocumentPayload` stopgap of 08:42 is taken out (no users left); `🔌️plugin/🦀️.rs` and `🧩️extension/🦀️.rs` equal their newest published heads.
- 10:30 `🎭️actor/🩺️diagnostics/🧪️tests/🧮️counters/🟦️.test.ts`: the runtime test import climbed one level too high (`../../../../../` to `../../../../`).
- 10:40 half batch of 10:14:02 (vcs `edit_identity` declared, file missing; seven files in store): all eight held at the version of 96ef48f5a5b4 by hold-version.py. NEVER publish them in the held state.
- 11:16 correction to the drawing export manifest: the two `dwg-snapshot-objects` dependencies were removed by our own Cargo preparation (they stood inside the managed section `🧩️ Capability Dependencies`, which `🗂️workspaces/🦀️cargo/🧩️capabilities` rewrites), not only by g1-m18's machine. They stand above the section now; guard stopped.
- 11:28 for the capture of 11:3x: files that others changed since 10:30 in plugin, layout and hub held at the b1da2490596a version (release file `🗑️generated/held/release-1127`); not a fault of theirs, only never compiled here.
- 12:0x vcs `edit-identity` arrived; the eight held files of 10:14:02 are back at the authors' versions. Nothing of others is held any more.

## Merge after the host-core split (12:45 on 23 December)

Three-way merges (`git merge-file`, base from the journal) restored our unpublished edits in: flow facade, host ghost-widget, clusters, node-facts host-glue, wgpu app-runtime, Shell deferred-menus (no conflicts). generation2d `node-graph-edit` (2 files, 2D-owned) imports the new `FlowHost*` traits. Not merged: replaced `Cargo.lock` files (root, hub, ✏️s, flow extensions), stdio drawing export `Cargo.toml`, generation3d inspection test.

## Admission splits (12:49 on 23 December)

New crates `semio-s-artifact-flow-flow-view-commands` (13 view commands + 3 window options out of `-mutations`) and `semio-s-artifact-flow-flow-editor-panels` (inspection panel + context menu out of `-editor`). Never compiled; `Cargo.lock` needs `repo cargo -- update --workspace`. `-editor` is 245,079 bytes (limit 262,144), above the requested 80 %: everything else in it names `FlowPlayApp`, which names it back.

**Condition for stacks B to D:** before they add code to `-editor` (93 %), split it a second time: a new top crate takes over the `-editor` name (app assembly), the rest becomes its dependency.

## Split read check (12:51 on 23 December)

`split-read-check.py` over the five brep split crates and brep-engine, view-commands, editor-panels, mutations, editor, host-edits, host-core: one fault, in `-editor-panels` (eight `use` lines naming the editor's route modules, carried from the old import list; removed). Not yet run on brep-engine's own further split, flow-brep, flow-brep-original-jobs, procedural-2d-editor, flow-draw, plugin-guest-contract.

## stdio-step admission (12:55 on 23 December)

`semio-s-artifact-stdio-step` compiled all 16 sources of `-step-geometry` a second time; it now depends on that crate and re-exports `geometry` (1 file, 186 active lines, was 17 files and 3663). `-step-geometry` (3977 lines of 4000) is not split: its reader root, writer and retained write and read modules name each other. Split check over stdio-step, engine-session, brep operators/modelling/stages, original-actor-context, original-turn-output and the 2D editor dispatch: nothing repaired.
- 13:04 half batch of 12:50:17 ("spawned jobs", 25 files in plugin and mcp; `🔄️turn/🧵️spawned-jobs/🦀️.rs` missing): all held at the b7c8d95c7d23 version, authors in `🗑️generated/held/12-50-17`. NEVER publish them in the held state.
- 13:0x spawned-jobs file arrived, the batch is complete and back at the authors' versions.

## Stopgap: `history_head_edit_id` (14:13 on 23 December)

Used by `🧵️instance` history-view and `🌉️mcp` artifact-history (delivered 12:50 and 13:03), defined in no tree and no fleet head. Added to `🎠️kernel/📜️history/🦀️.rs` (with `HistoryPatch::head_edit_id`) and exported in the framework facade. A guard takes it out if the author's definition arrives. Publication: may be published; by reading it passes all five cases of the author's corpus `🌉️mcp/🧪️tests/📖️shell-reads/🔣️.json` and matches the TypeScript twin `historyHeadEditIdV1`.
- 14:37 `🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs` (g1-m14, 13:23): new `walked_tree_targets` called `ArtifactView::with_render_context` in its old form; brought in line with the other callers of stack A (`None`, await, `with_instance`).

- 15:02 `history_head_edit_id`: g1-m14 published their definition (14:54); it replaced our `📜️history/🦀️.rs`, so ours is gone (`HistoryPatch::head_edit_id`, which nothing calls, with it). Restored from our lost copy: the `file-import.size` notice with `{offered}`/`{maximum}`, which their file does not have. The stopgap is closed.

- 15:03 flow `🎛️flow-play-app/🦀️.rs` (g1-m14 14:58) replaced our copy; three-way merge restored `flow::refuse_drawing_scene` on a faulted `drawScene` action (no conflicts).

## Open work (after the first served journeys): retained presence for flow (16:27 on 23 December)

`FlowPresence` uses `cold_transient_preparation_factory` (coordinator's decision), with `original_pack_value_operation_receiving!`. To return to `bounded_transient_preparation_factory`: three retained mutation leaves (set-preview-off-node-ids, set-camera, set-held-rows) with `dsl::Mutations(retained)`/`MutationLeaf`, their descriptor and payload schema JSON, a regenerated mutation-source-authority projection, `SnapshotProjection` on `FlowPresence` and `CameraJson`, hand-written wire/canonical/OpText keeping `{"kind","value"}`, and the changed call sites (evaluation job, tests). `held_rows` is bounded at the producer (256 rows, 65,536 bytes, refusal en+de); rows received from a peer are not checked against it.
