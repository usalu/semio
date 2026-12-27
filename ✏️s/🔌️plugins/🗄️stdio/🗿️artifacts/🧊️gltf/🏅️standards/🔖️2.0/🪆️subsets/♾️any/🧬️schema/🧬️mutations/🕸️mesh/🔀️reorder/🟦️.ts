/** 🔀️ `reorder-meshes` wire twin: the flat `Apply` payload `GltfReorderMeshesPayload` and the phase wire `ReorderMeshesMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireArray, gltfWireIndex, gltfWireObject, gltfWireRequired } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfReorderMeshesPayload {
  order: bigint[];
}

export type ReorderMeshesMutation = GltfApplyPhase<GltfReorderMeshesPayload>;

export const parseGltfReorderMeshesPayload = gltfWireObject<GltfReorderMeshesPayload>({ order: gltfWireRequired(gltfWireArray(gltfWireIndex)) });
export const parseReorderMeshesMutation = gltfWireApplyPhase(parseGltfReorderMeshesPayload);
