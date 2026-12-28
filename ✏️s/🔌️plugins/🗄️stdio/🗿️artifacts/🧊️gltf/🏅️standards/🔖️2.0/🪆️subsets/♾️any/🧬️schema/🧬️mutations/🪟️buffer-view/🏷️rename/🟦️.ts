/** 🏷️ `change-buffer-view-name` wire twin: the flat `Apply` payload `GltfChangeBufferViewNamePayload` and the phase wire `ChangeBufferViewNameMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireIndex, gltfWireNullable, gltfWireObject, gltfWireRequired, gltfWireString } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfChangeBufferViewNamePayload {
  bufferView: bigint;
  value: string | null;
}

export type ChangeBufferViewNameMutation = GltfApplyPhase<GltfChangeBufferViewNamePayload>;

export const parseGltfChangeBufferViewNamePayload = gltfWireObject<GltfChangeBufferViewNamePayload>({ bufferView: gltfWireRequired(gltfWireIndex), value: gltfWireRequired(gltfWireNullable(gltfWireString)) });
export const parseChangeBufferViewNameMutation = gltfWireApplyPhase(parseGltfChangeBufferViewNamePayload);
