/** 🛤️ `change-animation-channel` wire twin: the flat `Apply` payload `GltfChangeAnimationChannelPayload` and the phase wire `ChangeAnimationChannelMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireBoolean, gltfWireIndex, gltfWireNullable, gltfWireObject, gltfWireOptional, gltfWireRequired, parseGltfAnimationPath, type GltfAnimationPath } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfChangeAnimationChannelPayload {
  animation: bigint;
  channel: bigint;
  sampler: bigint;
  node: bigint | null;
  path: GltfAnimationPath;
  restoring?: boolean;
}

export type ChangeAnimationChannelMutation = GltfApplyPhase<GltfChangeAnimationChannelPayload>;

export const parseGltfChangeAnimationChannelPayload = gltfWireObject<GltfChangeAnimationChannelPayload>({ animation: gltfWireRequired(gltfWireIndex), channel: gltfWireRequired(gltfWireIndex), sampler: gltfWireRequired(gltfWireIndex), node: gltfWireRequired(gltfWireNullable(gltfWireIndex)), path: gltfWireRequired(parseGltfAnimationPath), restoring: gltfWireOptional(gltfWireBoolean) });
export const parseChangeAnimationChannelMutation = gltfWireApplyPhase(parseGltfChangeAnimationChannelPayload);
