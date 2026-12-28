/** 📝️ `change-sampler` wire twin: the flat `Apply` payload `GltfChangeSamplerPayload` and the phase wire `ChangeSamplerMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireIndex, gltfWireNullable, gltfWireObject, gltfWireRequired, gltfWireString } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfChangeSamplerPayload {
  sampler: bigint;
  name: string | null;
  magFilter: bigint | null;
  minFilter: bigint | null;
  wrapS: bigint;
  wrapT: bigint;
}

export type ChangeSamplerMutation = GltfApplyPhase<GltfChangeSamplerPayload>;

export const parseGltfChangeSamplerPayload = gltfWireObject<GltfChangeSamplerPayload>({ sampler: gltfWireRequired(gltfWireIndex), name: gltfWireRequired(gltfWireNullable(gltfWireString)), magFilter: gltfWireRequired(gltfWireNullable(gltfWireIndex)), minFilter: gltfWireRequired(gltfWireNullable(gltfWireIndex)), wrapS: gltfWireRequired(gltfWireIndex), wrapT: gltfWireRequired(gltfWireIndex) });
export const parseChangeSamplerMutation = gltfWireApplyPhase(parseGltfChangeSamplerPayload);
