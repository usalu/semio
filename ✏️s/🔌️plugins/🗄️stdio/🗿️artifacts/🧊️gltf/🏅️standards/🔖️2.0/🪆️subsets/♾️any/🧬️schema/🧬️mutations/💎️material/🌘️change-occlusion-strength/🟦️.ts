import type {Binary64} from "@semio-tech/framework/value/ieee754";
/** 🌘️ `change-material-occlusion-strength` wire twin: the flat `Apply` payload `GltfChangeMaterialOcclusionStrengthPayload` and the phase wire `ChangeMaterialOcclusionStrengthMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireIndex, gltfWireNumber, gltfWireObject, gltfWireRequired } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfChangeMaterialOcclusionStrengthPayload {
  material: bigint;
  value: Binary64;
}

export type ChangeMaterialOcclusionStrengthMutation = GltfApplyPhase<GltfChangeMaterialOcclusionStrengthPayload>;

export const parseGltfChangeMaterialOcclusionStrengthPayload = gltfWireObject<GltfChangeMaterialOcclusionStrengthPayload>({ material: gltfWireRequired(gltfWireIndex), value: gltfWireRequired(gltfWireNumber) });
export const parseChangeMaterialOcclusionStrengthMutation = gltfWireApplyPhase(parseGltfChangeMaterialOcclusionStrengthPayload);
