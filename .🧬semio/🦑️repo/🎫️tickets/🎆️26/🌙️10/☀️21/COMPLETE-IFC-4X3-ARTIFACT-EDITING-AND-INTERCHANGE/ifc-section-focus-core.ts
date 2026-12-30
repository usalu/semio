import {clipSectionTriangle, type SectionPlane} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/section.ts";
import type {IfcTriangleMesh} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry.ts";
import type {MeshBounds, Point} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/render.ts";

export async function sectionSelectionBounds(meshes: readonly IfcTriangleMesh[], id: string, plane: SectionPlane, yieldControl: () => Promise<void>, signal?: AbortSignal, progress?: (work: number) => void): Promise<MeshBounds | undefined> {
 let work = 0, bounds: MeshBounds | undefined;
 const checkpoint = async () => { signal?.throwIfAborted(); progress?.(work); await yieldControl(); signal?.throwIfAborted(); };
 signal?.throwIfAborted();
 for (const mesh of meshes) {
  if (++work % 256 === 0) await checkpoint();
  if (String(mesh.productId ?? mesh.entityId) !== id) continue;
  for (let i = 0; i < mesh.indices.length; i += 3) {
   const triangle = [mesh.positions[mesh.indices[i]!]!, mesh.positions[mesh.indices[i + 1]!]!, mesh.positions[mesh.indices[i + 2]!]!] as [Point, Point, Point];
   for (const face of clipSectionTriangle(triangle, plane)) for (const vertex of face) {
    const point = vertex.position;
    if (!bounds) bounds = { min: [...point], max: [...point] };
    else for (let axis = 0; axis < 3; axis++) {
     bounds.min[axis] = Math.min(bounds.min[axis]!, point[axis]!);
     bounds.max[axis] = Math.max(bounds.max[axis]!, point[axis]!);
    }
   }
   if (++work % 256 === 0) await checkpoint();
  }
 }
 signal?.throwIfAborted();
 return bounds;
}
