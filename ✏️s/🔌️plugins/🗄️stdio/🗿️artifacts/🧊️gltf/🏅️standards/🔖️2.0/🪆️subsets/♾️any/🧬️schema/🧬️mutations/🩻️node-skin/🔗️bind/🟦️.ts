/** 🔗️ `bind-node-skin` wire twin: the flat `Apply` payload `GltfBindNodeSkinPayload` and the phase wire `BindNodeSkinMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireBoolean, gltfWireIndex, gltfWireObject, gltfWireOptional, gltfWireRequired } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfBindNodeSkinPayload {
  node: bigint;
  skin: bigint;
  restoring?: boolean;
}

export type BindNodeSkinMutation = GltfApplyPhase<GltfBindNodeSkinPayload>;

export const parseGltfBindNodeSkinPayload = gltfWireObject<GltfBindNodeSkinPayload>({ node: gltfWireRequired(gltfWireIndex), skin: gltfWireRequired(gltfWireIndex), restoring: gltfWireOptional(gltfWireBoolean) });
export const parseBindNodeSkinMutation = gltfWireApplyPhase(parseGltfBindNodeSkinPayload);
