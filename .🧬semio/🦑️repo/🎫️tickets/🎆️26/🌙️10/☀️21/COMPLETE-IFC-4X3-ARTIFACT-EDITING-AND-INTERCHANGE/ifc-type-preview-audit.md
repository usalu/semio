# IFC type preview audit

The official pixel-texture boiler is a type-only asset. The inspected first-party paths do not expose a type-map preview distinct from the placed scene. No source mutation or product occurrence is needed or justified to expose one.

- TypeScript `🚪️io/geometry.ts:170-246` starts from `IFCPRODUCT`, follows its `IFCPRODUCTDEFINITIONSHAPE` and placement, and reports unvisited geometry as `geometry.unbound-item`. Its `IfcRepresentationCursor` handles mappings reached through a placed representation; this is reusable traversal, not a type-map entry point. The output mesh (`geometry.ts:29`) has positions, indices and optional normals but no UVs, textures, material or type/map identity. `🚪️io/gltf.ts:21-23` consumes that placed-product extraction and initializes empty texture/material arrays.
- Native owned glTF export (`🚪️io/native-gltf-export.rs:250-285, 436-443`) likewise visits product shapes, accepts explicit triangulated face sets, refuses mapped items and requires at least one supported Body. `🚪️io/native_gltf.rs:66-82` projects product scene geometry and refuses an empty scene. Neither is an exposed type-level preview; native owned export is narrower than the TypeScript evaluator. Native natural GLB publication rejects material and texture fields (`🚪️io/native-gltf-write.rs:168`).
- The unrelated BIM model importer `🚪️io/📥️import/🏗️ifc/🪑️components/🦀️.rs:61-119` follows mapped items only for product body bounds and replaces foreign geometry with a bounding cuboid; it is not a faithful type preview.

All `🚪️io` paths above, except the BIM importer, are relative to `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any`. The BIM importer is relative to `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`.

Implement a separate read-only type/map projection with explicit type and representation-map identity, a documented local frame and unit handling, shared mapping-origin/representation evaluation and original progress, cancellation and resource grants. Keep it separate from the product scene and preserve the original graph. Validate non-identity origins, nested maps, multiple maps, malformed references and unchanged STEP with language-agnostic cases and a third-party oracle. Texture fidelity additionally needs IFC pixel decoding, indexed texture-coordinate and style association, UV-aware mesh output and renderer/glTF material and texture publication; until then label the preview geometry-only and retain an explicit texture-loss diagnostic. Native and TypeScript parity must be verified independently.

This is a static source audit; no rendering, tests, or native execution were performed.

## Actual native editor viewport

The IFC4x3 editor `✏️editor/🦀️.rs:166` and viewer `👁️viewer/🦀️.rs:83` call IFC4 shared `🚪️io/📐️geometry/🦀️.rs:33-46::render_selected_in_context`, which invokes the IFC4 schema wrapper `🧬️schema/📐️geometry/🦀️.rs:14`, then the cross-standard projector `🏗️ifc/📐️geometry/🦀️.rs:171-211`. These editor paths are relative to the IFC4x3 subset identified above; the shared IFC4 paths are relative to `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any`.

The projector indexes the graph but its scene roots require argument 6 to reference a product definition/representation and pass `product_hint` (lines 191-210). It never roots traversal at a type representation map. `product_meshes` (lines 324-347) builds meshes with product and representation IDs; `item` supports `IFCMAPPEDITEM` and its map only when reached from such a product (lines 416-450). Therefore the boiler type alone cannot produce a viewport mesh through this route. This conclusion concerns code inspection, not an executed browser test.

The actual viewport payload is also geometry-only: shared `GeometryMesh` and `meshes_json` (lines 31-37, 108-125) serialize positions, computed normals and triangle indices, with no UV, material or texture data. IFC4 `render_scene` (lines 11-22) passes these mesh and instance JSON payloads to `world3d_scene`; it supplies no texture channel. This is separate from the narrower native owned glTF export described above.
