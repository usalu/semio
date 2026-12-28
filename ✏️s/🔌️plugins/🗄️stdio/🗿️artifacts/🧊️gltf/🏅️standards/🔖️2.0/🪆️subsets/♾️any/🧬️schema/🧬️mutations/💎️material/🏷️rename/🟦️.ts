/** 🏷️ `change-material-name` wire twin: the flat `Apply` payload `GltfChangeMaterialNamePayload` and the phase wire `ChangeMaterialNameMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireIndex, gltfWireNullable, gltfWireObject, gltfWireRequired, gltfWireString } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfChangeMaterialNamePayload {
  material: bigint;
  value: string | null;
}

export type ChangeMaterialNameMutation = GltfApplyPhase<GltfChangeMaterialNamePayload>;

export const parseGltfChangeMaterialNamePayload = gltfWireObject<GltfChangeMaterialNamePayload>({ material: gltfWireRequired(gltfWireIndex), value: gltfWireRequired(gltfWireNullable(gltfWireString)) });
export const parseChangeMaterialNameMutation = gltfWireApplyPhase(parseGltfChangeMaterialNamePayload);
