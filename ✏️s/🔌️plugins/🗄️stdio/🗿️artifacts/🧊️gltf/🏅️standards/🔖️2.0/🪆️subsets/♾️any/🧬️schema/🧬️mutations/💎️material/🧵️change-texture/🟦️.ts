/** 🧵️ `change-material-texture` wire twin: the flat `Apply` payload `GltfChangeMaterialTexturePayload` and the phase wire `ChangeMaterialTextureMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireBoolean, gltfWireIndex, gltfWireLiteral, gltfWireNullable, gltfWireObject, gltfWireOptional, gltfWireRequired, parseGltfTextureInfo, type GltfTextureInfo } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export type GltfMaterialTextureSlot = "baseColor" | "metallicRoughness" | "normal" | "occlusion" | "emissive";

export const parseGltfMaterialTextureSlot = gltfWireLiteral("baseColor", "metallicRoughness", "normal", "occlusion", "emissive");

export interface GltfChangeMaterialTexturePayload {
  material: bigint;
  slot: GltfMaterialTextureSlot;
  binding: GltfTextureInfo | null;
  prune: boolean;
  restoring?: boolean;
}

export type ChangeMaterialTextureMutation = GltfApplyPhase<GltfChangeMaterialTexturePayload>;

export const parseGltfChangeMaterialTexturePayload = gltfWireObject<GltfChangeMaterialTexturePayload>({ material: gltfWireRequired(gltfWireIndex), slot: gltfWireRequired(parseGltfMaterialTextureSlot), binding: gltfWireRequired(gltfWireNullable(parseGltfTextureInfo)), prune: gltfWireRequired(gltfWireBoolean), restoring: gltfWireOptional(gltfWireBoolean) });
export const parseChangeMaterialTextureMutation = gltfWireApplyPhase(parseGltfChangeMaterialTexturePayload);
