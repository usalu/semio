# 🔌️ Interfaces between BIM and the framework: OLD to NEW (2026-12-23, 08:45 to 09:10)

Read only: nothing was compiled, type-checked or run. OLD = `~/.frz/bim`, NEW = `~/.frz/live-1223`, UNDERLAY = `~/.frz/underlay2`, NOW = the live tree at about 09:05.

`M` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`, `F` = `🧰️framework/🔨️modules`, `O` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `DXF` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖋️dxf/🏅️standards/🔖️r12/🪆️subsets/📰️header/🚪️io/📝️text/📸️snapshot/📐️drawing`, `PDF` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🚪️io/📥️import/📐️drawing`. Line numbers: BIM in OLD; "(U)" = UNDERLAY.

**OLD is not a clean state of 22 December.** 73 of its files under `🧰️framework` and BIM written after 22.12. 16:34 differ from NEW or do not exist there. Several "changes" below are therefore our own patches that NEW never had, not framework changes. `patches.md` says which patch brings each one.

## 1. What breaks or changes BIM

### Breaks the build

| # | Item | OLD to NEW | BIM places | Effect | Fix |
| --- | --- | --- | --- | --- | --- |
| 1 | module `turn_refusal` of `semio-framework-job` | NEW declares `#[path="🚧️turn-verdict/🦀️.rs"]`, the file is not in the clone (it reached this machine at 08:39, after the clone) | none directly; every BIM crate depends on the job crate | **compile**, wasm and native | take a new clone. NOW has the file |
| 2 | `semio_os_spr::payload_reference` | new module in the replication crate; `O/🏪️store/🔄️sync/🖥️native/🎭️actor/🫥️actor-payloads/🦀️.rs:6` and `…/🖥️native/🧪️tests/🫥️payload-reference/🦀️.rs:6` import it from `semio_os_spr`, which does not pass it on. **Also so in NOW** | none directly; hits native builds that switch on the kernel feature `sync`. The wasm guest does not link this crate | **compile**, native | `O/📡️spr/🦀️.rs:71`: add `payload_reference` to `pub use crate::io::binary::causal::{…}` (the replication glue exports it there, line 143) |
| 3 | `UtilityDefinition.group_label` | our patch; the field does not exist in NEW | `M/✏️editor/🪛️utilities/🦀️.rs:127-128`, (U) `:129-130` | **compile** | apply `host-input-group-label-empty-state-1223.patch` (framework part: manifest action, layout declaration, schema, both shells). Without it: delete `group_label` at both lines and `GROUPS` at 107-119, and the shell shows raw group ids |
| 4 | `semio_plugin::DocumentExtent`, `NaturalFileStream::measured`, `DocumentExtent::taken` | our patch 0b; absent in NEW | (U) `M/✏️editor/🎮️commands/🖇️underlays/🦀️.rs:22, 136, 144, 169-174, 219-221` | **compile** (underlays only) | apply the Rust part of `1223e/0b`. Do not just delete the calls, see row 11 |
| 5 | `DxfPiece`, `DxfStyle`, `DxfStyling`, `DxfText`, `GLYPH_ADVANCE` of the stdio DXF reader | exist only in UNDERLAY's stdio | (U) `M/🚪️io/📥️import/🖇️underlay/🦀️.rs:22`; `…/🖇️underlay/🧪️tests/🔬️unit/🦀️.rs:14` | **compile** (underlays only) | bring UNDERLAY's `DXF` folder (`1223e/1-drawing-parsers`). NEW did not change that folder against OLD |
| 6 | `PdfPageCursor`, `PdfPageRefusal` of the stdio PDF reader | same | (U) `M/🚪️io/📥️import/🖇️underlay/🦀️.rs:23` | **compile** (underlays only) | bring UNDERLAY's `PDF` folder and the changed `…/🪄️replace-page/🧪️tests/🔬️unit/📦️packages/🦀️rust/Cargo.toml` (same patch). NEW did not change that folder |
| 7 | test module `declared_action_law` | only in NEW's BIM: `M/✏️editor/🖥️play-app/🦀️.rs:606-608` names `🧪️tests/🚧️declared-action-law/🦀️.rs`, which exists in no tree, also not NOW | same place | **compile of the BIM tests** (`cfg(test)`), only if NEW's BIM is taken | remove the three lines, or wait for the file |
| 8 | lock files | model lock in NEW adds `semio-framework-pixels-adjust`, `-pixels-tiles` and drops 22 `semio-s-artifact-stdio-ifc2x3/ifc4-catalog-*-NN` packages; hub lock adds more than 40 packages | `🏢️model/Cargo.lock`, `🌎️hub/Cargo.lock` | `--locked` fails with OLD's or UNDERLAY's model lock | start from NEW's locks and add the underlay packages (`…-mut-any-193`, `…-model-shell`, `…-underlay-commands`, `…-underlay-kit`, `…-stdio-dxf-snapshot`) with their dependency lines, or regenerate |

### Compiles, behaves differently

| # | Item | OLD to NEW | BIM places | Effect | Fix |
| --- | --- | --- | --- | --- | --- |
| 9 | `CHANNEL_VERSION` | 26 to 27 | committed descriptor `🌎️hub/🧩️compositions/🏙️bim/🧩️component/🔣️.json` and `🛂️.descriptor.semio` | guest and host refuse each other when only one is rebuilt. The committed descriptors are stale **in both trees**: OLD says 25, NEW says 26. The deployed catalog refuses stale-channel descriptors | build guest, host and site from the same tree, then regenerate both descriptor files. The new descriptor format also knows `childSlots` and `commitWitnessVersion`; both are optional and stay out for BIM |
| 10 | `triangulate` and the solids built on it | a ring that crosses itself, a hole outside or overlapping holes: OLD gave an approximate result, NEW gives **no triangles** and fills the new field `refusal`. `extrude_loops`, `prism_between`, the sweeps and the roof surface then give an **empty mesh** | direct: `M/🖌️render/🌡️envelope/🦀️.rs:164`; `M/🧬️schema/💡️inferences/` `🌡️energy-envelope/🦀️.rs:644`, `🖼️view-linework/🏛️vertical/🦀️.rs:39`, `🧊️element-solids/🧷️wall-sweeps/🦀️.rs:161`, `🧱️wall-layout/🔗️joins/🦀️.rs:305`. Through solids, in `🧊️element-solids/`: `⬜️slabs:39`, `🏛️columns:82,86`, `🏠️roofs:220`, `🔲️ceilings:43`, `🛝️ramps:256`, `🛤️railings:124,152`, `🪜️stairs:129,187`, `➖️beams:113`; `🧬️families/🧊️solids:161,174` | such an element disappears in 3D and exports; in a section only its filled face. `wall-sweeps:161` builds the sides without caps, so an open solid; `energy-envelope:644` loses the surfaces of a room with holes; `joins:305` treats the band as covering nothing | no change needed to compile. Run the solid, linework, energy and house tests. Then read `refusal` at the five direct calls: return an empty mesh at `wall-sweeps:161`, raise a finding elsewhere |
| 11 | edit and archive limits | `DOCUMENT_BACKBONE_BATCH_MAXIMUM_PAYLOAD_BYTES` 256 KiB to 64 MiB; one edit 1 to 64 MiB; saved archive 16 to 80 MiB; one command stays 8 MiB; one operation stays 256 KiB | (U) `M/🚪️io/📥️import/🖇️underlay/🦀️.rs:31` (`IMPORT_LIMIT`), `…/🖼️picture/🦀️.rs:11-13`, `…/〰️linework/🦀️.rs:156, 324-326, 352`; `M/🧪️tests/🗄️document-size/🟦️.ts` | `IMPORT_LIMIT` rises from 240 KiB to about 63.9 MiB, so the model limit (6 MiB) and the room from row 4 decide instead. Chunks of 96 KiB stay below the operation limit. Without `measured`, `admitted` skips the check (`🖇️underlays/🦀️.rs:169`) and a document can be saved that no longer opens | needs row 4. `COUNT_LIMIT` (16 MiB, line 33) is now below `IMPORT_LIMIT`: a refused drawing is counted no further; harmless, raise it or drop it. The unit tests already branch on both cases |
| 12 | `artifact_persisted_binary_operation!` | installs `with_original_encoded_binary_receiving` instead of `with_original_binary_receiving`: the binary frame is now what is published, compared and hashed. Same trait bounds. `artifact_persisted_encoded_binary_operation!` is gone | `M/🚪️io/💾️binary/🧬️mutations/🦀️.rs:29` (model edits), `M/✏️editor/👥️presence/🦀️.rs:237`. `M/🖌️render/🪟️window-config/🦀️.rs:184` already calls the new form | hashes of edits change. Documents and hub data written by an OLD build may not match | none in code; start with empty local and hub data |
| 13 | `offset_regions` | error type `BooleanError` to `OffsetError`; overlapping input is merged first; a miter limit below 1 is refused | `M/🧬️schema/💡️inferences/🏠️spaces/🦀️.rs:271`, its unit test | compiles (`unwrap_or_default`). One region and limit 2.0: the same area is expected | none; run the spaces tests |
| 14 | `TriMesh::welded`, `TriMesh::unwelded` | missing normals were `[0,0,0]`, now computed from the faces | `M/🚪️io/📤️export/🏗️ifc/🧊️brep/🦀️.rs:10, 31` | normals change only for a mesh that had none | none |
| 15 | JPEG step decoder | whole-byte samples and one band of rows instead of `f64` planes; reads progressive files; `new`, `with_pixel_limit`, `step` keep their signatures | (U) `M/🚪️io/📥️import/🖇️underlay/🖼️picture/🦀️.rs:170, 227`; `M/🚪️io/📤️export/🖇️underlays/🦀️.rs:300, 328` | less memory; colours can differ by a rounding step (the test allows 12). Progressive files are still refused by BIM itself (`picture:74`) | none. Optional: accept `0xc2` and correct the text `bim.underlay.progressive-jpeg` |
| 16 | size of a scene publication | NEW also counts items and bytes and keeps room for the tool trace, not only nodes | the surfaces of plan, section, sheet and 3D window | a large scene can move from inline to pages, or send content over more turns. Same functions and signatures | none; check a large model by hand |
| 17 | `copy`, `cut`, `paste` for agents | NEW previews them from the editor's own clipboard hooks (`clipboard_emit`) | `M/✏️editor/🖥️play-app/🦀️.rs:472` and the hooks after it | agents can now copy and paste in BIM; people see no change | none |
| 18 | a refusal inside a retained command | becomes a fault of the command instead of a failed turn | `M/✏️editor/🎮️commands/`: `📄️export-sheets/🦀️.rs:227`, `📊️export-schedule-csv/🧵️.rs:169`, `📤️export-model/🦀️.rs:339`, `📤️export-model/🌿️gbxml/🦀️.rs:125`, `🔎️analyse-model/🦀️.rs:47`, (U) `🖇️underlays/🪟️windows/🦀️.rs:114`; `M/✏️editor/🗃️io-and-retained-commands/🦀️.rs:66` | the person gets the message; the program no longer fails | none |

## 2. Earlier findings

| Finding | Verdict |
| --- | --- |
| fields of `HistoryLoad` | outdated. New type in NEW with `redo, head, edits, archive_bytes, archive`; all places that build it fit. BIM never names it |
| `decode_history_observed` | outdated. Defined, passed on, and its one caller fits. BIM never names it |
| styling tokens | true, but not for BIM. NEW lacks `DAG_*` and header sizes and has smaller row heights; BIM uses no styling token |
| host-edits manifest | not for BIM. `semio-os-flow-host-edits` is new; its manifest is complete, a workspace member, and all paths resolve. It is not in BIM's closure |

## 3. The other direction: files in NEW that expect the new framework

- **BIM: none.** NEW's 17 differing BIM files are not ahead; 13 of them lack our group labels and empty states (`empty_record`, `empty_state`, `model_starts`, `GROUPS`). The rest: member order and lock files, the `semio-s-artifact-bim-model-kit` dev-dependency of the 3D window (harmless), and row 7.
- So take **OLD's or UNDERLAY's BIM**, not NEW's. NEW's React hosts already draw `emptyState`.
- **stdio: take NEW's**, with rows 5 and 6 on top. The IFC catalogs are now decoded from `catalog.ifcpack` instead of generated Rust; `build_catalog()` is unchanged. No import between stdio and framework is broken in NEW.
- The schema index `O/🗣️dsl/✨️derive/🗂️schema-document-index/✏️s/🔌️plugins/🏙️bim.json` misses `copy-elements-to-storeys` in NEW, and the seven underlay mutations in every tree. No schema refers to them, so nothing breaks today; regenerate it with `repo run @semio-tech/dsl-derive-rs:generate-schema-index`.

## 4. Used by BIM, changed, no effect

- `Mutation::references`, `MutationKind::references`: `ImageReference` to `StoredReference`. BIM does not override them; the derive writes the new type, and `protocol` exports it.
- New trait methods, all with a default: `ArtifactEditor::{config_follows_document_edit, peer_overlay_fingerprint}`, `ArtifactViewer::tool_run_blocker`, `ArtifactStoreSnapshot::paged_snapshot_expansion`, `Deserializer::deserialize_noticed`.
- New private or defaulted fields on types BIM only names: `ArtifactPendingView`, `BoundedArtifactCommandWork`, `PluginManifest`.
- Kernel `Event` (new `RunJob`) and `Effect` (payload attributes): BIM builds and matches `Effect` only, with a catch-all.
- `HistoryTransitionKind::Load`, new `VcsError` cases, `ArtifactMediaExportPoll::Running.total_bytes`: BIM matches none of them.
- `document_archive`: the free function is gone, the app method the underlay test calls is still there.
- Derives: the value derive accepts one more path (`value::bytes::text`); nothing new is asked of the using crate.
- Test kit: archive loads restart the host step without an armed meter; `close_registered_fixture_app` keeps its signature.
- Cargo: root manifest (members only), `.cargo/config.toml` and toolchain fit. All workspace dependencies, paths, package names and features that BIM's closure asks for exist in NEW, for OLD's and UNDERLAY's BIM. The manifests ask for the same external crates and versions. New framework crates in the closure: `tool-run`, `tool-run-entities`, `pixels-adjust`, `pixels-tiles`, `store-sync-folder`, `original-actor-context`, `original-turn-output`; BIM names none.
- TypeScript: 38 framework files are imported by BIM and its hub composition, 34 are identical. `shard-client/wire` (new optional field), causal backbone and wire contracts (limits, row 11) and the browser launcher (script heap bound) keep the names BIM imports. The BIM site variant is the same in both trees.

## 5. Method and numbers

Scripts: `/private/tmp/claude-501/s/535325226550/scratchpad/api` (`check.py`, `items.py`, `dif.py`, `tr.py`, `cargo.py`, `lock.py`, `ts.py`).

1. The closure of the BIM model, the bridge and `semio-hub-bim-component` with `names.py`: 12,181 files in OLD, 12,306 in NEW; about 990 crates.
2. All imports resolved in NEW, and in NEW with OLD's and with UNDERLAY's BIM put in place. Unresolved: 8, 8 and 17 lines; OLD itself has 6. The two that are new in NEW are both row 2. UNDERLAY adds nine: the eight names of rows 4 to 6 and one DXF test import that is unresolved in UNDERLAY as well.
3. Every item (signature, fields, variants, trait methods, `impl` headers, macros, constants, reexports) extracted on both sides, about 138,000 each. 713 changed framework items share a name with a word in BIM; 166 of them exist in OLD. I read those as a list and in full where BIM could mean them; most are other items with a common name such as `run` or `close`.
4. Function bodies: 442 production files of the closure differ. I read the ones on BIM's path (declaration, window, clipboard, retained command, regions, triangulation, mesh, persisted operations, limits, JPEG), about 60 files.

## 6. What this cannot see

- **Type inference, trait resolution, borrow checking, lints.** A method called on a value whose type BIM never names is found only by the method's name.
- **Changed bodies that I did not read:** tool run, store replay and hydration, hub sync, reactor turns. BIM runs through them.
- Code generated by macros was compared through the macro source, not expanded.
- `cfg` and features: all branches are treated as active.
- Whether NEW compiles by itself. Its files come from several machines at different moments; NOW had already moved on while I read.
- Whether any BIM test values change (rows 10, 13, 14). Only a run can tell.
