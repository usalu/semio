/** 🌱️ `create-image` wire twin: the flat `Apply` payload `GltfCreateImagePayload` and the phase wire `CreateImageMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireBoolean, gltfWireIndex, gltfWireObject, gltfWireOptional, gltfWireRequired, parseGltfImage, type GltfImage } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfCreateImagePayload {
  position: bigint;
  image?: GltfImage;
  restoring?: boolean;
}

export type CreateImageMutation = GltfApplyPhase<GltfCreateImagePayload>;

export const parseGltfCreateImagePayload = gltfWireObject<GltfCreateImagePayload>({ position: gltfWireRequired(gltfWireIndex), image: gltfWireOptional(parseGltfImage), restoring: gltfWireOptional(gltfWireBoolean) });
export const parseCreateImageMutation = gltfWireApplyPhase(parseGltfCreateImagePayload);
