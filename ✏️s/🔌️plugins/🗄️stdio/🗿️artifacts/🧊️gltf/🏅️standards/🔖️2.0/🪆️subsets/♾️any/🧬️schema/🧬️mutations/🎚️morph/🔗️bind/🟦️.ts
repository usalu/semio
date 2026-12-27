/** 🔗️ `bind-morph-target-attribute` wire twin: the flat `Apply` payload `GltfBindMorphTargetAttributePayload` and the phase wire `BindMorphTargetAttributeMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireBoolean, gltfWireIndex, gltfWireObject, gltfWireOptional, gltfWireRequired, gltfWireString } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfBindMorphTargetAttributePayload {
  mesh: bigint;
  primitive: bigint;
  target: bigint;
  semantic: string;
  accessor: bigint;
  restoring?: boolean;
}

export type BindMorphTargetAttributeMutation = GltfApplyPhase<GltfBindMorphTargetAttributePayload>;

export const parseGltfBindMorphTargetAttributePayload = gltfWireObject<GltfBindMorphTargetAttributePayload>({ mesh: gltfWireRequired(gltfWireIndex), primitive: gltfWireRequired(gltfWireIndex), target: gltfWireRequired(gltfWireIndex), semantic: gltfWireRequired(gltfWireString), accessor: gltfWireRequired(gltfWireIndex), restoring: gltfWireOptional(gltfWireBoolean) });
export const parseBindMorphTargetAttributeMutation = gltfWireApplyPhase(parseGltfBindMorphTargetAttributePayload);
