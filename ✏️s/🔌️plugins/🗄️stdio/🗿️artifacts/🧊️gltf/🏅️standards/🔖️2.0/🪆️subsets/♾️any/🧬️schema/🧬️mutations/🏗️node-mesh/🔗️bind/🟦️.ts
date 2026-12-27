/** 🔗️ `bind-node-mesh` wire twin: the flat `Apply` payload `GltfBindNodeMeshPayload` and the phase wire `BindNodeMeshMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireBoolean, gltfWireIndex, gltfWireObject, gltfWireOptional, gltfWireRequired } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfBindNodeMeshPayload {
  node: bigint;
  mesh: bigint;
  restoring?: boolean;
}

export type BindNodeMeshMutation = GltfApplyPhase<GltfBindNodeMeshPayload>;

export const parseGltfBindNodeMeshPayload = gltfWireObject<GltfBindNodeMeshPayload>({ node: gltfWireRequired(gltfWireIndex), mesh: gltfWireRequired(gltfWireIndex), restoring: gltfWireOptional(gltfWireBoolean) });
export const parseBindNodeMeshMutation = gltfWireApplyPhase(parseGltfBindNodeMeshPayload);
