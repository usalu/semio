
## 2026-12-23 core -> mirrors: new mutation `splice-mesh` and diff field `meshDeltas`
Rust: `🧬️schema/🕸️mesh/✂️delta` (`LowpolyMeshDelta`: vertices/halfedges/faces runs `{start, values}`, `vertexCount`/`halfedgeCount`/`faceCount`/`uvSeams`/`materials`/`textures` nullable, `attributes`, `removedAttributes`), `🧬️mutations/✂️splice-mesh` (`{objectId, delta}`, binary tag 23), `LowpolyObjectPatchEntry.meshDeltas` (omitted when empty). Please add to the JSON/GraphQL/proto/TypeScript mirrors of mesh, diff and mutations, to the oracle catalog's `mutationManifests` with a committed quintet, and to `mutate-lowpoly-1`'s Python implementation (the catalog `kinds` entry is done).

## 2026-12-23 uv -> mirrors: new commands
`packUvIslands`, `averageUvScale`, `projectUv {kind?}`, `seamByAngle {angle?}`, `transformUv {translateU?, translateV?, angle?, scaleU?, scaleV?, mirror?}`, `snapUv`, `alignUv {edge?}`, `distributeUv {axis?}`; `markUvSeam` lost `edgeIds`; `canvasPointerUp` gained `shift?`, `ctrl?`; the lowpoly transient gained `uv: [{window, objectId, mode, path, corners, leaf?}]`; utilities `uvSelect`, `uvLasso`, `uvMove`, `uvRotate`, `uvScale`; faults `lowpoly.uv.{unwrap,margin,behind-camera,islands-needed}`. No new mutation: every UV edit is a `splice-mesh`. Please carry these into the descriptor and command/schema mirrors.

## multiuser (23 December): new optional fields, please mirror (GraphQL, proto, TypeScript of mutations and diff)
`LowpolyPaintLayer.id`; `layerId` on remove/rename/visible/opacity/blend/reorder/duplicate/apply-stroke/edit layer leaves; `newId` on duplicate; `topology` on move/rotate/scale-selection and set-vertex-positions; `base` on splice-mesh and create-mesh. Done already: the JSON schemas (leaves and snapshot), TypeScript snapshot type and parser, SQLite.

## 2026-12-23 22:05 mirrors: done
splice-mesh, mesh delta, layer ids, topology/base, groups: mirrored; test green on every mirror. UV commands pass (descriptor follows the component build). Left to core: the splice-mesh quintet and Python verb (request in core.md).
