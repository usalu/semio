/** 📝️ `change-texture` wire twin: the flat `Apply` payload `GltfChangeTexturePayload` and the phase wire `ChangeTextureMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireBoolean, gltfWireIndex, gltfWireNullable, gltfWireObject, gltfWireOptional, gltfWireRequired, gltfWireString } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfChangeTexturePayload {
  texture: bigint;
  name: string | null;
  source: bigint | null;
  sampler: bigint | null;
  restoring?: boolean;
}

export type ChangeTextureMutation = GltfApplyPhase<GltfChangeTexturePayload>;

export const parseGltfChangeTexturePayload = gltfWireObject<GltfChangeTexturePayload>({ texture: gltfWireRequired(gltfWireIndex), name: gltfWireRequired(gltfWireNullable(gltfWireString)), source: gltfWireRequired(gltfWireNullable(gltfWireIndex)), sampler: gltfWireRequired(gltfWireNullable(gltfWireIndex)), restoring: gltfWireOptional(gltfWireBoolean) });
export const parseChangeTextureMutation = gltfWireApplyPhase(parseGltfChangeTexturePayload);
