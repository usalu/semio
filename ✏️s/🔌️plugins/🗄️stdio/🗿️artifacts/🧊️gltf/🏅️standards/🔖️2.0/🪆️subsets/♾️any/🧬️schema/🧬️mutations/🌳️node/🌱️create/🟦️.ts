/** 🌱️ `create-node` wire twin: the flat `Apply` payload `GltfCreateNodePayload` and the phase wire `CreateNodeMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireBoolean, gltfWireIndex, gltfWireObject, gltfWireOptional, gltfWireRequired, parseGltfNode, type GltfNode } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfCreateNodePayload {
  position: bigint;
  node?: GltfNode;
  restoring?: boolean;
}

export type CreateNodeMutation = GltfApplyPhase<GltfCreateNodePayload>;

export const parseGltfCreateNodePayload = gltfWireObject<GltfCreateNodePayload>({ position: gltfWireRequired(gltfWireIndex), node: gltfWireOptional(parseGltfNode), restoring: gltfWireOptional(gltfWireBoolean) });
export const parseCreateNodeMutation = gltfWireApplyPhase(parseGltfCreateNodePayload);
