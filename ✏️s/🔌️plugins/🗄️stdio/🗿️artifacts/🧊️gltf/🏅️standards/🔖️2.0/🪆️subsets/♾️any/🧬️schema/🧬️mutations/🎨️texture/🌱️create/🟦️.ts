/** 🌱️ `create-texture` wire twin: the flat `Apply` payload `GltfCreateTexturePayload` and the phase wire `CreateTextureMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireBoolean, gltfWireIndex, gltfWireObject, gltfWireOptional, gltfWireRequired, parseGltfTexture, type GltfTexture } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfCreateTexturePayload {
  position: bigint;
  texture?: GltfTexture;
  restoring?: boolean;
}

export type CreateTextureMutation = GltfApplyPhase<GltfCreateTexturePayload>;

export const parseGltfCreateTexturePayload = gltfWireObject<GltfCreateTexturePayload>({ position: gltfWireRequired(gltfWireIndex), texture: gltfWireOptional(parseGltfTexture), restoring: gltfWireOptional(gltfWireBoolean) });
export const parseCreateTextureMutation = gltfWireApplyPhase(parseGltfCreateTexturePayload);
