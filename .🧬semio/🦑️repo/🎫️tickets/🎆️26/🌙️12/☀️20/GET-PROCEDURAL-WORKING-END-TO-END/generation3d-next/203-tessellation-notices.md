# 203 — tessellation notices

Unapplied, on top of stacks B+C+D (`patch -p1 -F0 --dry-run` clean on a fresh copy of that base). Not compiled, no test run.

## Forwarded

| Path | How |
|---|---|
| `brep.io.exportStl` / `exportObj` / `exportDwg`, direct and stepped | `SteppedMeshExport::adjustments` → `$notices` of the operator output (one shared `MeshText` route) |
| Retained certified STL/OBJ | refuses (`UnsupportedOwner`) when the certified primitive preview may be at its 96-segment budget, or the deflection is not positive; the direct-route fallback then exports, with the same mesh and notices as direct |
| `brep.mesh.fromBrep` | the job keeps the `TessellationReport`; direct evaluation drains the same job |
| `exportShapes` (GLB) | answer carries `$notices`; generation3d editor and viewer show one bilingual `Notify` after the download. An explicit deflection that is not positive now reaches the tessellator instead of silently becoming 0.01 |

## Not forwarded: the `tessellate` capability (preview)

Row 1.2 stays open for the preview. It is not a matter of adding a member to the answer:

- `GeometryStep::Ready` carries only the mesh; the three preview routes (certified primitive, planar, general) drop or never build a report, and finished meshes are cached without it.
- `FlowPreviewCompletedReceiver` in the flow host accepts exactly the 11 known members and rejects any other, so an extended answer breaks every preview until the receiver, `FlowPreviewMesh` and their retained demands change with it.
- No surface shows a preview notice yet.
- The certified primitive preview clamps to 96 segments silently (radius 10 below deflection 0.0054).

Consequence: generation3d STL/OBJ export reads the retained preview meshes, so that export path is still silent. Only STEP/GLB go through `exportShapes`.

## Test

`🧪️tests/🔬️unit/📣️tessellation-notices.rs` with `🔣️tessellation-notices.json` (test target `tessellation-notices`). Oracle: chord height `r (1 - cos(pi / n))` of the exported cylinder's base circle. No third-party mesher cross-check. The `fromBrep` case refines a sphere to the 20 000 point budget and is slow in a debug build.
