# 🔌️ Live tree: plugin fixes from the build copy

Scope: the 61 rows of `c-plugins.judged.tsv` (all below `✏️s/🔌️plugins`) and the references of `missing-✏️s.tsv`. Nothing was built or run.

## Live will not compile (not changed, another machine's feature)

The FEM adaptive-analysis app side is present in live (`🖥️app-surface`, `📌️surface-pin`, `🔁️adaptive-pass`), but these parts it needs are **not** in live (nor in the build copy):

| Missing | Used at (below `✏️s/🔌️plugins/🏗️fem/🗿️artifacts`) |
|---|---|
| `semio_s_fem_mesh::MeshBuild`, `MeshBuildStage` (no definition anywhere) | `🧊️3d/…/✏️editor/🧵️session/🦀️.rs:9,10`, `🎞️visual-job/🦀️.rs:15,16`, `🎞️visual-job/surface-mesh.rs:374` |
| public `semio_ui_scene::World3dSnapshotStore` (private in `🌍️world3d-snapshot/🦀️.rs:255`; `world3d_snapshot_begin` takes one argument, `:289`) | `🧵️session/🦀️.rs:50`, `🎞️visual-job/🦀️.rs:54`, `📄️page-job/🦀️.rs:112,210,539,590,641` |
| `ArtifactView::linked_window_transient` | `🧊️3d/…/🖥️play-app/🦀️.rs:765`, `◻️2d/…/🎛️play-app-editor/🦀️.rs:798` |

Also: `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/👯️copy-elements/📦️packages/🦀️rust/🦀️.rs:22` mounts `🪜️copy-elements-to-storeys/🦀️.rs`, which does not exist (mount published by g1-m15, 23 00:45; the source is in no journal, git commit, lost folder or build copy).

## Judged files

| Path | Decision | Reason |
|---|---|---|
| `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🧪️tests/pdf-native-scale-fixture.json` | deleted by its owner | journal delete; the copy equals the published text (no edit of ours) and nothing live mounts it |
| `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🧪️tests/pdf-native-scale-test.rs` | deleted by its owner | journal delete; the copy equals the published text (no edit of ours) and nothing live mounts it |
| `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎚️set-filter-amount/🦀️.rs` | deleted by its owner | journal delete; the copy equals the published text (no edit of ours) and nothing live mounts it |
| `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/▶️run-extension-action/🦀️.rs` | deleted by its owner | journal delete; the copy equals the published text (no edit of ours) and nothing live mounts it |
| `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔌️toggle-extension/🧪️tests/🔬️unit/🦀️.rs` | deleted by its owner | journal delete; the copy equals the published text (no edit of ours) and nothing live mounts it |
| `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔌️toggle-extension/🦀️.rs` | deleted by its owner | journal delete; the copy equals the published text (no edit of ours) and nothing live mounts it |
| `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎚️set-graph-parameter/🦀️.rs` | deleted by its owner | journal delete; the copy equals the published text (no edit of ours) and nothing live mounts it |
| `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🧪️tests/🧫️fixtures/🖍️preview-primitives.schema.json` | deleted by its owner | journal delete; the copy equals the published text (no edit of ours) and nothing live mounts it |
| `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🧪️tests/🧫️fixtures/🖍️preview-primitives.json` | deleted by its owner | journal delete; the copy equals the published text (no edit of ours) and nothing live mounts it |
| `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎯️command-runtime/📦️packages/🦀️rust/Cargo.toml` | deleted by its owner | journal delete; the copy equals the published text (no edit of ours) and nothing live mounts it |
| `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🌱️create-page-drawing/🧵️runtime.rs` | deleted by its owner | journal delete; the copy equals the published text (no edit of ours) and nothing live mounts it |
| `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🌱️page-genesis/🦀️.rs` | deleted by its owner | journal delete; the copy equals the published text (no edit of ours) and nothing live mounts it |
| `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained-command-factories/🌱️page-genesis/🦀️.rs` | deleted by its owner | journal delete; the copy equals the published text (no edit of ours) and nothing live mounts it |
| `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️edit-path/🧵️simplify/🦀️.rs` | deleted by its owner | journal delete; the copy equals the published text (no edit of ours) and nothing live mounts it |
| `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️edit-path/🧵️simplify/🧪️tests/🔬️unit/🦀️.rs` | deleted by its owner | journal delete; the copy equals the published text (no edit of ours) and nothing live mounts it |
| `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎛️edit-selection/🗂️stack/🗺️selection/🦀️.rs` | deleted by its owner | journal delete; the copy equals the published text (no edit of ours) and nothing live mounts it |
| `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧮️geometry/📷️framing/🔣️.json` | deleted by its owner | journal delete; the copy equals the published text (no edit of ours) and nothing live mounts it |
| `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/✏️editing/📉️simplify/🦀️.rs` | deleted by its owner | journal delete; the copy equals the published text (no edit of ours) and nothing live mounts it |
| `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/📷️framing/🦀️.rs` | deleted by its owner | journal delete; the copy equals the published text (no edit of ours) and nothing live mounts it |
| `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/📷️framing/🧪️tests/🔬️unit/🦀️.rs` | deleted by its owner | journal delete; the copy equals the published text (no edit of ours) and nothing live mounts it |
| `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎯️command-runtime/🦀️.rs` | deleted by its owner | journal delete; the copy equals the published text (no edit of ours) and nothing live mounts it |
| `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧱️create-layout-app/🦀️.rs` | already covered | live has the same declarations in its own wording |
| `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs` | already covered | merge changes nothing in live |
| `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎭️mask-from-selection/🧪️tests/🦀️.rs` | already covered | live uses the typed `RasterBlendMode` in another spelling |
| `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧪️tests/🥣️companion/🖼️pixel-edit/🦀️.rs` | already covered | live uses the typed `RasterBlendMode` in another spelling |
| `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs` | already covered | live uses the typed `RasterBlendMode` in another spelling |
| `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/⚖️authoring-law/🦀️.rs` | already covered | live uses the typed `RasterBlendMode` in another spelling |
| `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🤝️two-client-collaboration/🦀️.rs` | already covered | live uses the typed `RasterBlendMode` in another spelling |
| `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🧭️layer-and-camera-laws/🦀️.rs` | already covered | live uses the typed `RasterBlendMode` in another spelling |
| `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧭topology/🧪️tests/🔬️unit/🦀️.rs` | already covered | live uses the typed `RasterBlendMode` in another spelling |
| `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🧪️tests/🔬️asset-capacity-vectors/🦀️.rs` | already covered | live uses the typed `RasterBlendMode` in another spelling |
| `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🧪️tests/🔬️layer-tree-delta/🦀️.rs` | already covered | live uses the typed `RasterBlendMode` in another spelling |
| `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🎨change-layer-blend-mode/🧪️tests/💡️switches/🦀️.rs` | already covered | live uses the typed `RasterBlendMode` in another spelling |
| `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️layout-play-app/🦀️.rs` | already covered | merge changes nothing in live |
| `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧲️merge-layers/🧵️work/🦀️.rs` | already covered | live has the same declarations in its own wording |
| `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🧰️context/🦀️.rs` | already covered | merge changes nothing in live |
| `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎛️flow-play-app/🦀️.rs` | ported | lost declared-action law of the flow editor (test only) |
| `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🚀️app-assembly/🦀️.rs` | already covered | live declares these arguments; `runExtensionAction` was deleted by g1-m22 |
| `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️play-app/🦀️.rs` | ported | lost mount of the existing declared-action law (test only) |
| `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧵️session/📸️snapshot-preflight/🦀️.rs` | ported | load identity is `["load", case, load]` as the snapshot, scene and inspection code read it; the `pub(super)` removal stays out |
| `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🔌️json-io-and-arg-helpers/🦀️.rs` | copy-only by design | copy drops the `geometry:in` port that live's play-app and unit tests use |
| `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs` | already covered | live has the same declarations in its own wording |
| `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔌️app-assembly/🦀️.rs` | already covered | live has the same declarations in its own wording |
| `✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎛️writer-play-app-editor-and-constructor/🦀️.rs` | already covered | merge changes nothing in live |
| `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️play-app/🦀️.rs` | already covered | merge changes nothing in live |
| `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📋️manifest/🦀️.rs` | already covered | merge changes nothing in live |
| `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` | already covered | live mounts the viewer declared-action law |
| `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs` | already covered | merge changes nothing in live |
| `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️play-app/🦀️.rs` | already covered | merge changes nothing in live |
| `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` | already covered | merge changes nothing in live |
| `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml` | already covered | merge changes nothing in live |
| `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️app/🦀️.rs` | already covered | merge changes nothing in live |
| `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🧩️mutation-candidate/↩️inverse/🦀️.rs` | already covered | live has the same declarations in its own wording |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧭️app-manifest/🦀️.rs` | already covered | merge changes nothing in live |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪟️editor-and-interaction-scope/🦀️.rs` | already covered | merge changes nothing in live |
| `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧵️session/🦀️.rs` | copy-only by design | edit unmounts adaptive analysis / ToolRun / linked window of another machine |
| `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧵️session/🎞️visual-job/🦀️.rs` | copy-only by design | edit unmounts adaptive analysis / ToolRun / linked window of another machine |
| `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧵️session/🎞️visual-job/📄️page-job/🦀️.rs` | copy-only by design | edit unmounts adaptive analysis / ToolRun / linked window of another machine (live page-job already passes `case.id`) |
| `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧵️session/🚀️session-api/🦀️.rs` | copy-only by design | edit unmounts adaptive analysis / ToolRun / linked window of another machine |
| `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🖥️play-app/🦀️.rs` | copy-only by design | edit unmounts adaptive analysis / ToolRun / linked window of another machine |
| `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎛️play-app-editor/🦀️.rs` | copy-only by design | edit unmounts adaptive analysis / ToolRun / linked window of another machine |

## Flow and layout files of `put-back-files.txt`

The only such entry is `✏️s/🧑‍💻dev/🌊️flow/Cargo.lock`; `report-wfc-merge.md` (follow-ups 2 and 5) settled the flow and layout sources. Nothing changed here.

## Really missing mounts

Energy paths below are under `🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations`.

| Target | Referenced by | Build affected | Result |
|---|---|---|---|
| `🏙️bim` `🪜️copy-elements-to-storeys/🦀️.rs` | crate `semio-s-artifact-bim-model-mut-any-179` | **non-test** | open: no source found; `CopyElementsToStoreys` is used by the model mutation enum and the clipboard |
| `🧳️native/🌱️construction/🧪️tests/🧰️leaf/🦀️.rs` (28) | `🧪️native` tests of the energy mutation domain crates | `cfg(test)` only | repointed to `🧳️native-lifecycle/…`, where the file is (folder was split) |
| `🧳️native/🔹️single/🧩️transform/🧪️tests/🧰️law/🦀️.rs` (2) | site `🧪️native` tests | `cfg(test)` only | repointed to `🧳️native-singletons/…` |
| `🧳️native/🔗️root/🧪️tests/🔣️.json` | `🔋️model/🔗️root/🧪️tests/🦀️.rs` | `cfg(test)` only | repointed to `🧳️native-singletons/…` |
| fem 3D `📥️geometry-import/🧪️tests/🔣️.json`, `🎞️results/surface-source.json` | fem 3D tests | `cfg(test)` only | restored by the coordinator from g1-m05 |
| draw `📥️import-image/🧪️tests/🧫️fixtures/🔎️content/🔣️.json` | `🧪️tests/🔬️unit/🟦️.ts` | TypeScript test only | open: not in git, build copy or journal |
| `🗄️stdio` ifc `🧪️laws-1` (3), dwg `🏷️written-dialect` (1) | stdio tests | out of scope | not touched |
| `🕸️bindings/cad_geometry.js`, flow extension template (2) | dev cad, `📄️template/🟦️.ts` | none | generated binding / string literals of a template |

Publisher of the energy references: no machine can be named. They are not in the 48 h journal; git added them with archivist commit 706 (28 Oct), and commit 710 (29 Oct) removed the old `🧳️native/🌱️construction` folder.

Not verified: the domain crate I looked at (`…-mut-construction`) lists no dev-dependencies although its tests use `serde_json`, so the energy `cfg(test)` builds may still fail after the repoint.

## Other observations

- `journal-index.py` reports these FEM files as older than their newest published version (g1-m15, 17 Dec): `🏗️fem/⚙️engine/🖥️app-surface/🕸️mesh-panel/{🔢️spec,🖼️render}/🦀️.rs` and `…/🪜️solve-step/🍓️staged-step/🔒️face-support-stages/🦀️.rs`. Not in my list, not touched.
