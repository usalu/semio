/** 🏷️ `change-animation-name` wire twin: the flat `Apply` payload `GltfChangeAnimationNamePayload` and the phase wire `ChangeAnimationNameMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireIndex, gltfWireNullable, gltfWireObject, gltfWireRequired, gltfWireString } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfChangeAnimationNamePayload {
  animation: bigint;
  value: string | null;
}

export type ChangeAnimationNameMutation = GltfApplyPhase<GltfChangeAnimationNamePayload>;

export const parseGltfChangeAnimationNamePayload = gltfWireObject<GltfChangeAnimationNamePayload>({ animation: gltfWireRequired(gltfWireIndex), value: gltfWireRequired(gltfWireNullable(gltfWireString)) });
export const parseChangeAnimationNameMutation = gltfWireApplyPhase(parseGltfChangeAnimationNamePayload);
