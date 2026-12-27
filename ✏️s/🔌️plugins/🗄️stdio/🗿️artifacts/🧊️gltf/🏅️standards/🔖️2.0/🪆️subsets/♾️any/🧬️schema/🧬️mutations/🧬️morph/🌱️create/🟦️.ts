/** 🌱️ `create-morph-target` wire twin: the flat `Apply` payload `GltfCreateMorphTargetPayload` and the phase wire `CreateMorphTargetMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireBoolean, gltfWireIndex, gltfWireObject, gltfWireOptional, gltfWireRequired, parseGltfMorphTarget, type GltfMorphTarget } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfCreateMorphTargetPayload {
  mesh: bigint;
  primitive: bigint;
  position: bigint;
  target?: GltfMorphTarget;
  restoring?: boolean;
}

export type CreateMorphTargetMutation = GltfApplyPhase<GltfCreateMorphTargetPayload>;

export const parseGltfCreateMorphTargetPayload = gltfWireObject<GltfCreateMorphTargetPayload>({ mesh: gltfWireRequired(gltfWireIndex), primitive: gltfWireRequired(gltfWireIndex), position: gltfWireRequired(gltfWireIndex), target: gltfWireOptional(parseGltfMorphTarget), restoring: gltfWireOptional(gltfWireBoolean) });
export const parseCreateMorphTargetMutation = gltfWireApplyPhase(parseGltfCreateMorphTargetPayload);
