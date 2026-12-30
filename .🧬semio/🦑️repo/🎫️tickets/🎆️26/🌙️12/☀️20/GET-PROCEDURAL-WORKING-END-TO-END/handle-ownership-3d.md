# 🧊️ Geometry handle ownership in 3D (browser, separate wasm components)

Static source reading only. No build, test or browser run.

## Verdict

No 3D consumer looks a brep handle up in a local kernel store. The 2D fault (empty store in the editor) does not exist in 3D.

## Path shorthands

- `BREP` = `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep`
- `FLOW` = `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow`
- `G3` = `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any`

## How the components split

- Brep extension: one cdylib (`BREP/🧩️component/🦀️.rs`, `extension_exports!`). It serves `evaluate`, `tessellate` and their cancels (`BREP/🦀️.rs:352,361-369`). `tessellate` runs against its own session (`BREP/💡️inferences/📐️geometry/🦀️.rs:19`).
- Handle claiming: the editor's `FlowEvalSession` sends the handles it holds (`FLOW/🖥️host/⏱️eval-session/🧩️extension-generation-and-preview-retention/🦀️.rs:15`, sent at `G3/🧵️preview-eval/⏱️tick-and-resolve/🦀️.rs` after a converged tick). The extension retains them (`BREP/🦀️.rs:372-380`).
- Generation3d addresses the extension by id `brep` (`FLOW/🖼️preview/🧊️mesh/🦀️.rs:8,42`), with `evaluate` (`G3/🧵️preview-eval/⏱️tick-and-resolve/🦀️.rs:285`) and `tessellate` (`FLOW/🖼️preview/📥️tessellation/🦀️.rs:183-196`).
- What the editor keeps: evaluation channels (handle strings, numbers, inline meshes) and a preview mesh cache filled from `tessellate` answers. It keeps no brep bodies.

"Owner" below means the body is read inside the brep extension, and the consumer sees only its answer. "Value" means no handle crosses: the whole shape travels as a `ShapeValue` and is imported before use.

## Consumers

| Consumer | Route | Owner or local | File:line | Verdict |
|---|---|---|---|---|
| Preview tessellation (editor) | tick → `preview_tessellate_invocations` → `tessellate` → `flowTessellateResolve` → retained receiver → session mesh cache | Owner (retained, cancellable) | `G3/🧵️preview-eval/🧊️preview-geometry/🧵️session/🦀️.rs:90`; `FLOW/🖼️preview/📥️tessellation/🦀️.rs:34,183-196` | OK |
| Preview edges | Same mesh answer (`edge_positions`, `edge_ids`) | Owner | `FLOW/🎒️mesh/🦀️.rs:105-108` | OK |
| 3D window / mesh table | `session.preview_mesh(handle)` | Cache of owner answers | `FLOW/🖼️preview/🗃️table/🦀️.rs:35`; `G3/🧵️preview-eval/📦️preview-mesh-table/🦀️.rs:37-39` | OK |
| 3D viewer | Own `FlowEvalSession`, same chain and receiver | Owner | `G3/👁️viewer/🪪️view-constants-and-instance-operation-owner/🦀️.rs:92-101`; `G3/👁️viewer/🌐️flow-eval-chain-and-bounded-job-factory/🦀️.rs:17,104-123` | OK |
| Selection / picking | `componentSource{handle,revision}` + mesh `componentReferences` from the tessellate answer | Cache of owner answers | `G3/✏️editor/🎯️selection/🦀️.rs:144-157`; `G3/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🦀️.rs:414-416` | OK |
| Gumball pivot | Inline mesh data in the eval value, or mesh cache | No handle lookup | `G3/✏️editor/🎯️selection/🦀️.rs:130-141` | OK |
| Measurements (`brep.measure.*`) | Extension `evaluate`; numbers return in eval channels; inspector reads values | Owner | `BREP/🦀️.rs:124-133`; `G3/✏️editor/📌️panels/🔍️inspection/🦀️.rs:148-156` | OK |
| Export STL, OBJ (retained route) | Direct handle selector → slot in session mesh cache → cursor | Cache of owner answers | `G3/✏️editor/📤️stl-export/📥️source/🦀️.rs:31,80-107`; `G3/✏️editor/📤️stl-export/🧵️work/🦀️.rs:115-136` | OK |
| Export PLY, glTF, LAS, DWG, and STL/OBJ fallback (editor) | `retained_meshes` → `export_meshes_from_evaluation` | Cache of owner answers; a missing mesh is a named error | `G3/✏️editor/🎮️commands/📤️export-document/🦀️.rs:73`; `G3/🧵️preview-eval/🦀️.rs:239-260` | OK |
| Export (viewer) | Same function over the viewer session | Cache of owner answers | `G3/👁️viewer/🔀️flow-eval-and-document-io-routes/🦀️.rs:172-174`; `G3/👁️viewer/🎮️commands/📤️export-document/🦀️.rs:33` | OK |
| Media ports `geometry:out`, `geometry:<format>` | Instance owner's session | Cache of owner answers | `G3/✏️editor/🪟️artifact-editor-impl/🦀️.rs:214-235` | OK |
| Export txt / `artifact:out` | Document only | No geometry | `G3/✏️editor/🪟️artifact-editor-impl/🦀️.rs:204-211` | OK |
| Import (stl, obj, ply, gltf, dwg, json, txt) | Deserializer → document edit; no kernel | No handle | `G3/✏️editor/🎮️commands/📥️import-document/🦀️.rs:118` | OK |
| Flow nodes `brep.io.export*` / `import*` (STEP, STL, OBJ, DWG) | Operators inside the extension; text or bytes go inline in the eval answer | Owner | `BREP/🦀️.rs:139-145`; `BREP/📏️measure-utilities-and-io/🦀️.rs:138-180` | OK (size: see gaps) |
| `✅️analysis-check` | Fresh `KernelSession`, imports both `ShapeValue` operands, then reads | Value (local store, filled first) | `G3/🧬️schema/💡️inferences/📐️geometry/✅️analysis-check/🦀️.rs:183-190`; `…/⚙️compute/🦀️.rs:156-184` | OK |
| `🔗️brep-boolean` | `Work` session imports each source `ShapeValue` before using handles | Value (local store, filled first) | `…/📐️geometry/⏱️phased-job/🦀️.rs:81-86`; `…/🔗️brep-boolean/🦀️.rs:250-253` | OK |

GLB and STEP are not in generation3d's `exportDocument` roster (`G3/🚪️io/🦀️.rs:62-68`). STEP exists as a brep flow node and as a value-based native interchange compute (`G3/🚪️io/📐️geometry/💾️brep-interchange`).

`analysis-check` and `brep-boolean` belong to generation3d's own geometry inference service (`G3` host, `🔨️modules/🏠️host/📐️geometry-service`), not to the live preview path.

## Fix column, and the 2D retained-read shape

There is no broken consumer, so no fix is needed and no new read should be added.

The 2D shape (`readScene`/`readSceneCancel`: pages, receipts, progress, cancel) already has its 3D counterpart in `tessellate`/`tessellateCancel`. The read lives in the brep extension (`BREP/📐️tessellate/🦀️.rs`) and is received by `PreviewTessellateReceive`. It is addressed by handle + tolerance, not by handle + content hash.

A 2D-style law "no process-local store outside the owning component" would need care in 3D: generation3d links the brep engine for its value-based computes. The law should forbid looking up a foreign handle, not forbid a `KernelSession` that imports `ShapeValue`s.

## Gaps and unknowns (not handle ownership)

- The tessellate answer carries the whole mesh in one result (`BREP/📐️tessellate/🦀️.rs:32,128`). `chunk_mesh_base64` (`FLOW/🎒️mesh/🦀️.rs:294`) has no caller in the searched sources. Kernel routing refuses answers above 8 MiB (`🧰️framework/🔨️modules/🎠️kernel/🔀️extension-routing/🦀️.rs:8,62`). Unknown: whether the browser host applies that cap or pages past it. If it applies, large meshes need a paged mesh read in the brep extension.
- Unknown: same cap question for large `brep.io.export*` text in an `evaluate` answer.
- Unknown: `analysis.*` and `brep.boolean.*` ids have no registration in the brep flow extension (which registers `brep.bool.*`). Whether those generation3d kinds evaluate in the live browser editor, and which UI calls the geometry inference service there, was not traced.
- Export geometry is the preview mesh, so it follows the preview tolerance.
- Runtime behavior in the browser was not observed.

## Answer cap

Static reading only; sizes are computed or estimated, not measured. This answers the two cap unknowns under "Gaps".

### The cap
- 8,388,608 B: `🧰️framework/🔨️modules/⏱️trace/🧮️memory/🦀️.rs:67`, TS twin `…/🟦️.ts:18`.
- Browser: applied in `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧩️module-loader/🟦️.ts:509` (`invoke`, refuses `extension.answer-too-large`; no paging past it). Also `:367` (completion) and `🧰️framework/🔨️modules/🎠️kernel/🔀️extension-routing/🦀️.rs:8,62` (native).

### `tessellate` wire format
- Binary Pack, not JSON or base64, one answer for the whole mesh (`BREP/📐️tessellate/🦀️.rs:32-40,128`). `chunk_mesh_base64` and `meshPack` are not used.
- Map of 11 fields; `mesh` is a map of generic lists (`🧰️framework/🔨️modules/🏗️mesh-engine/🌲️canonical/🦀️.rs:23-31`, encoder `…/🎒️pack/🌱️value/🛫️encode/🫳️borrowed/🦀️.rs` `projected_dynamic`).
- A float is 9 B (tag + f64). An integer is tag + LEB128: 2, 3 or 4 B; the `u32::MAX` vertex id of a surface vertex is 6 B.
- Per mesh vertex: 54 B (position + normal), plus 6 B `vertexIds` when the body has topological vertices.
- Per triangle: 3 indices ≈ 12 B, `faceIds` 2-3 B.
- Per edge segment: 54 B `edgePositions` + 3-4 B `edgeIds`. Per face, edge and vertex: one label string in `componentReferences`, ≈ 7 B.

Surface only (edges and labels excluded, so these are upper bounds):

| Mesh shape | Vertices per triangle | B per triangle | Triangles under cap |
|---|---|---|---|
| Smooth, no topological vertices | 0.5 | 41 | ≈ 204,000 |
| Smooth, with `vertexIds` | 0.5 | 44 | ≈ 190,000 |
| Planar quad faces | 2 | ≈ 135 | ≈ 62,000 |
| Unshared triangles | 3 | ≈ 195 | ≈ 43,000 |

An ordinary 200,000-triangle model reaches the cap: ≈ 8.8 MB with vertex ids, before edges. Faceted models reach it far earlier.

### `evaluate` export answers
JSON text (`flow_extension_sdk::evaluate_invoke_json`). The export is one string channel inside the whole evaluation answer, so other outputs share the cap (`BREP/📏️measure-utilities-and-io/🦀️.rs:123-180`).

| Format | Wire | Fits under cap | File at the limit |
|---|---|---|---|
| STL (`brep.io.exportStl`) | base64 of binary STL (84 + 50 B per triangle), ≈ 66.7 B per triangle | ≈ 125,800 triangles | binary 6.29 MB; the same mesh as ASCII ≈ 30 MB (estimate; brep writes no ASCII) |
| OBJ (`brep.io.exportObj`) | text inline, newlines escaped; ≈ 77 B per triangle on a smooth mesh (`v`, `vn`, `f a//a`) | ≈ 109,000 triangles (estimate) | ≈ 8 MB |
| STEP (`brep.io.exportStep`) | text inline, newlines escaped; ≈ 2.6 KB per face, from a 6-face, 15.4 KB OpenCASCADE fixture, not our writer | ≈ 3,000 faces (rough) | ≈ 8 MB |
| GLB | no `brep.io` GLB operator | not applicable | — |

Editor `exportDocument` (STL, OBJ, PLY, glTF) reads the preview mesh cache, not these answers. It has no export answer under this cap, but a body whose `tessellate` answer is refused has no mesh to export.

### What the user sees today
`tessellate` over the cap, browser:
1. `module-loader/🟦️.ts:509` throws; `🏛️ShellHost/🔌️extension-runtime/🟦️.ts:162-171` turns it into a fault and completes `flowTessellateResolve` with `ok:false`, `output:null` (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/⏲️tasks/🔗️extension-continuation/🦀️.rs:75-78`).
2. The editor accepts it as a valid reply. `🌊️flow/🖼️preview/📥️tessellation/🦀️.rs:53-56,77-78` marks the request `Failed` and drops the fault: code, sizes and message are lost.
3. Status JSON shows phase `failed`, "Failed" / "Fehlgeschlagen", with a `diagnosticCount` but no entry for this fault (`G3/🧵️preview-eval/📈️status-json/🦀️.rs:202-216`). The body gets no mesh and the run counts it under `meshDiagnostics` (`G3/🧵️preview-eval/⏯️tool-run/🦀️.rs:247-249`). The same request is not retried (`📥️tessellation/🦀️.rs:149`).

`evaluate` over the cap: the fault is kept, and status shows "Geometry extension unavailable" plus "Geometry extension 'brep' could not evaluate" with `faultCode` and `faultMessage` (`status-json/🦀️.rs:159-176`). The wording is wrong for a size refusal.

Unknown: the rendered pixels, whether an earlier shard or guest limit fires first, and the native shell's handling of the binary `tessellate` answer.

Fix direction: page the mesh read in the brep extension, encode numeric arrays as byte blobs (`encode_mesh_pack` layout, 4 B per scalar), and keep the fault text on `Failed`.
