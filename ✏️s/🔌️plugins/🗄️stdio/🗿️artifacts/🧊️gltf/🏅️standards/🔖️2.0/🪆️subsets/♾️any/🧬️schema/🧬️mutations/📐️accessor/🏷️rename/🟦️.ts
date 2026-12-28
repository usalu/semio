/** 🏷️ `change-accessor-name` wire twin: the flat `Apply` payload `GltfChangeAccessorNamePayload` and the phase wire `ChangeAccessorNameMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireIndex, gltfWireNullable, gltfWireObject, gltfWireRequired, gltfWireString } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfChangeAccessorNamePayload {
  accessor: bigint;
  value: string | null;
}

export type ChangeAccessorNameMutation = GltfApplyPhase<GltfChangeAccessorNamePayload>;

export const parseGltfChangeAccessorNamePayload = gltfWireObject<GltfChangeAccessorNamePayload>({ accessor: gltfWireRequired(gltfWireIndex), value: gltfWireRequired(gltfWireNullable(gltfWireString)) });
export const parseChangeAccessorNameMutation = gltfWireApplyPhase(parseGltfChangeAccessorNamePayload);
