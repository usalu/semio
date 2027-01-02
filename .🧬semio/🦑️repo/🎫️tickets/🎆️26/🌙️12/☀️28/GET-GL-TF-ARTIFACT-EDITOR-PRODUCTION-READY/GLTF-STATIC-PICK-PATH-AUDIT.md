# glTF static picking paths and admission

The canonical stdio glTF scene emits mesh `content` and instance records with matrices in `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/👁️viewer/🧩️surface/🪟️viewport/🦀️.rs:183–204`. It does not emit a URL in this lane. Materialized mesh data follows the World3d instance-layer path. The paths below are relative to `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/`.

`🧱️instance-layers/🟦️.tsx:385–415` chooses detailed nodes or batches. At up to 512 instances the detailed path is used. Above that count, structural and transient cases remain detailed; other instances are planned as batches or merged draws. The planner in `🧩️instance-batches/🟦️.ts:147–170` chooses an instanced draw for repeated meshes or non-bakeable meshes. The matrix-bearing glTF records can make a mesh non-bakeable. A normal large scene can therefore reach both detailed meshes and instanced draws.

Detailed triangle data reaches `WorldInstanceNode/🟦️.tsx:236–259` and `🎨️mesh-render/🟦️.tsx` through `PaintTexturedMesh`, with `worldSurfaceRaycast` when the selection policy allows surface answers. Its outer mesh ref must preserve morph binding. This is the narrow static worker integration point.

`🧱️instance-layers/🧩️instance-batch-layer/🟦️.tsx:68–101` constructs an `InstancedMesh` using `worldInstancedRaycast`. That raycast uses a plain mesh probe with each candidate instance world matrix and returns hits with the original instance object and `instanceId`. A normal mesh worker lease on the whole instanced object cannot preserve this per-instance transform and identity. Reject it until a dedicated batch adapter shares prepared geometry while retaining per-instance candidate selection, transforms, ordering, identity, progressive updates and bounds. Merged draws also have separate ownership and must not be assumed covered.

The `meshRecord.url` branch in `WorldInstanceNode/🟦️.tsx` uses `🧩️glb-surface/🟦️.tsx:227–299`. Its cloned loaded subtree uses native Three mesh raycast and is a generic URL asset route, not the content lane traced above. It is not automatically accelerated by the detailed static lease. Future coverage needs subtree traversal, child transforms, mesh kinds, clone replacement and disposal handling. Catalogue-drop also uses this component with picking disabled.

## Lifetime and admission

A Three `Mesh` check alone is insufficient: `InstancedMesh` and `SkinnedMesh` are mesh subclasses, and the world rig can mark a plain mesh as skinned and replace its vertex-position implementation. The rig stage `🎞️rig/🎭️stage/🟦️.ts` mutates posed state and revision. Morph and skin inputs are routed as structural detailed records by `🧱️instance-layers/🟦️.tsx:396–401`. Exclude deformed meshes from the static owner, and revalidate the admission before picks and publication, including after stage initialization. An initially static mesh must not retain a valid lease after its geometry, pose capabilities, topology or revision changes.

Materials can be replaced while geometry remains: detailed appearance and the URL scene clone both manage material lifetimes separately. The worker query must use the current mesh material and current group topology, and detached/replaced mesh references must release their lease. A material side change should affect the next query without assuming the previous material still exists. Per-canvas disposal and failure must remove pending registrations or explicitly use the synchronous fallback.

## Focused verification cases

- On the content lane, compare a large neutral triangle mesh with Three raycast below and above the 512-instance split. Verify a detailed static mesh admits the owner and an instanced batch remains on its correct existing path, retaining `instanceId` and candidate transforms. Include a selected instance changing between batch and detailed paths.
- Verify skin, position morphs and a plain mesh subsequently made skinned are excluded or synchronously invalidated before a pick and before publication. Test geometry, index, groups, draw range and ref replacement during preparation.
- Swap single and grouped materials including front, back and double sides while retaining geometry; compare hit, normal, UV and near/far behavior with Three. Dispose or unmount with work pending and verify no stale publication or indefinite gate.
- Exercise a URL-backed GLB with multiple transformed children and a clone/material replacement; confirm native picking and disposal remain correct until a separately owned subtree integration exists. Include instanced and deformed children when adding that integration.

This was a source audit; no broad build or mounted browser test was run.
