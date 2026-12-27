/** 🌱️ `create-animation` wire twin: the flat `Apply` payload `GltfCreateAnimationPayload` and the phase wire `CreateAnimationMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireBoolean, gltfWireIndex, gltfWireObject, gltfWireOptional, gltfWireRequired, parseGltfAnimation, type GltfAnimation } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfCreateAnimationPayload {
  position: bigint;
  animation?: GltfAnimation;
  restoring?: boolean;
}

export type CreateAnimationMutation = GltfApplyPhase<GltfCreateAnimationPayload>;

export const parseGltfCreateAnimationPayload = gltfWireObject<GltfCreateAnimationPayload>({ position: gltfWireRequired(gltfWireIndex), animation: gltfWireOptional(parseGltfAnimation), restoring: gltfWireOptional(gltfWireBoolean) });
export const parseCreateAnimationMutation = gltfWireApplyPhase(parseGltfCreateAnimationPayload);
