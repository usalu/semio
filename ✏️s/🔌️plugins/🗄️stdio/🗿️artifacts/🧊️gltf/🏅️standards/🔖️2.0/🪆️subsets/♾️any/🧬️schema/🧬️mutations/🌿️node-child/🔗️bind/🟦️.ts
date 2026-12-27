/** 🔗️ `bind-node-child` wire twin: the flat `Apply` payload `GltfBindNodeChildPayload` and the phase wire `BindNodeChildMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireBoolean, gltfWireIndex, gltfWireObject, gltfWireOptional, gltfWireRequired } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfBindNodeChildPayload {
  parent: bigint;
  child: bigint;
  position: bigint;
  restoring?: boolean;
}

export type BindNodeChildMutation = GltfApplyPhase<GltfBindNodeChildPayload>;

export const parseGltfBindNodeChildPayload = gltfWireObject<GltfBindNodeChildPayload>({ parent: gltfWireRequired(gltfWireIndex), child: gltfWireRequired(gltfWireIndex), position: gltfWireRequired(gltfWireIndex), restoring: gltfWireOptional(gltfWireBoolean) });
export const parseBindNodeChildMutation = gltfWireApplyPhase(parseGltfBindNodeChildPayload);
