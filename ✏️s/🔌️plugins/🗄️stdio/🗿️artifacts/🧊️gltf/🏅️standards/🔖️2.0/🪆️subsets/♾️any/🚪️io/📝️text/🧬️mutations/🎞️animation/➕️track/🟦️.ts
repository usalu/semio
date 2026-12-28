/** ➕️ Native JSON lowering of the atomic animation track mutation. */
import type { GltfChangeAnimationTrackPayload } from "../../../../../🧬️schema/🧬️mutations/🎞️animation/➕️track/🟦️.ts";
export type * from "../../../../../🧬️schema/🧬️mutations/🎞️animation/➕️track/🟦️.ts";
import { gltfWireBoolean, gltfWireIndex, gltfWireObject, gltfWireRequired, parseGltfAnimationSampler, parseGltfAnimationChannel } from "../../../📸️snapshot/🔣️json/🟦️.ts";
import { gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";
export const parseGltfChangeAnimationTrackPayload = gltfWireObject<GltfChangeAnimationTrackPayload>({ animation: gltfWireRequired(gltfWireIndex), sampler: gltfWireRequired(parseGltfAnimationSampler), channel: gltfWireRequired(parseGltfAnimationChannel), remove: gltfWireRequired(gltfWireBoolean) });
export const parseChangeAnimationTrackMutation = gltfWireApplyPhase(parseGltfChangeAnimationTrackPayload);
