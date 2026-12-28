/** ➕️ The atomic animation track mutation wire.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireBoolean, gltfWireIndex, gltfWireObject, gltfWireRequired, parseGltfAnimationSampler, parseGltfAnimationChannel, type GltfAnimationSampler, type GltfAnimationChannel } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfChangeAnimationTrackPayload { animation: bigint; sampler: GltfAnimationSampler; channel: GltfAnimationChannel; remove: boolean }
export type ChangeAnimationTrackMutation = GltfApplyPhase<GltfChangeAnimationTrackPayload>;
export const parseGltfChangeAnimationTrackPayload = gltfWireObject<GltfChangeAnimationTrackPayload>({ animation: gltfWireRequired(gltfWireIndex), sampler: gltfWireRequired(parseGltfAnimationSampler), channel: gltfWireRequired(parseGltfAnimationChannel), remove: gltfWireRequired(gltfWireBoolean) });
export const parseChangeAnimationTrackMutation = gltfWireApplyPhase(parseGltfChangeAnimationTrackPayload);
