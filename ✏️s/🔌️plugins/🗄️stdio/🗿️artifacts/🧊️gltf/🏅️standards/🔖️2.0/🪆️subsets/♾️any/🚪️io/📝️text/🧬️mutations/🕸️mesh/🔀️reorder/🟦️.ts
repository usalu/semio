/** 🚪️ Native JSON member lowering with canonical semantic models. */
import type {GltfReorderMeshesPayload,ReorderMeshesMutation} from "../../../../../🧬️schema/🧬️mutations/🕸️mesh/🔀️reorder/🟦️.ts";
export type * from "../../../../../🧬️schema/🧬️mutations/🕸️mesh/🔀️reorder/🟦️.ts";
/** 🔀️ `reorder-meshes` wire twin: the flat `Apply` payload `GltfReorderMeshesPayload` and the phase wire `ReorderMeshesMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireArray, gltfWireIndex, gltfWireObject, gltfWireRequired } from "../../../📸️snapshot/🔣️json/🟦️.ts";
import { gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export const parseGltfReorderMeshesPayload = gltfWireObject<GltfReorderMeshesPayload>({ order: gltfWireRequired(gltfWireArray(gltfWireIndex)) });
export const parseReorderMeshesMutation = gltfWireApplyPhase(parseGltfReorderMeshesPayload);
