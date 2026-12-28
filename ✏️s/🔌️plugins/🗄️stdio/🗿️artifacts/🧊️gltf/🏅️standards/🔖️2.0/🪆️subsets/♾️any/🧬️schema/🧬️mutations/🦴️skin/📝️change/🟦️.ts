/** 📝️ `change-skin` wire twin: the flat `Apply` payload `GltfChangeSkinPayload` and the phase wire `ChangeSkinMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireArray, gltfWireBoolean, gltfWireIndex, gltfWireNullable, gltfWireObject, gltfWireOptional, gltfWireRequired, gltfWireString } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfChangeSkinPayload {
  skin: bigint;
  name: string | null;
  joints: bigint[];
  skeleton: bigint | null;
  inverseBindMatrices: bigint | null;
  restoring?: boolean;
}

export type ChangeSkinMutation = GltfApplyPhase<GltfChangeSkinPayload>;

export const parseGltfChangeSkinPayload = gltfWireObject<GltfChangeSkinPayload>({ skin: gltfWireRequired(gltfWireIndex), name: gltfWireRequired(gltfWireNullable(gltfWireString)), joints: gltfWireRequired(gltfWireArray(gltfWireIndex)), skeleton: gltfWireRequired(gltfWireNullable(gltfWireIndex)), inverseBindMatrices: gltfWireRequired(gltfWireNullable(gltfWireIndex)), restoring: gltfWireOptional(gltfWireBoolean) });
export const parseChangeSkinMutation = gltfWireApplyPhase(parseGltfChangeSkinPayload);
