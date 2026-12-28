/** 📈️ `change-animation-sampler` wire twin: the flat `Apply` payload `GltfChangeAnimationSamplerPayload` and the phase wire `ChangeAnimationSamplerMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireBoolean, gltfWireIndex, gltfWireObject, gltfWireOptional, gltfWireRequired, parseGltfInterpolation, type GltfInterpolation } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfChangeAnimationSamplerPayload {
  animation: bigint;
  sampler: bigint;
  input: bigint;
  output: bigint;
  interpolation: GltfInterpolation;
  restoring?: boolean;
}

export type ChangeAnimationSamplerMutation = GltfApplyPhase<GltfChangeAnimationSamplerPayload>;

export const parseGltfChangeAnimationSamplerPayload = gltfWireObject<GltfChangeAnimationSamplerPayload>({ animation: gltfWireRequired(gltfWireIndex), sampler: gltfWireRequired(gltfWireIndex), input: gltfWireRequired(gltfWireIndex), output: gltfWireRequired(gltfWireIndex), interpolation: gltfWireRequired(parseGltfInterpolation), restoring: gltfWireOptional(gltfWireBoolean) });
export const parseChangeAnimationSamplerMutation = gltfWireApplyPhase(parseGltfChangeAnimationSamplerPayload);
