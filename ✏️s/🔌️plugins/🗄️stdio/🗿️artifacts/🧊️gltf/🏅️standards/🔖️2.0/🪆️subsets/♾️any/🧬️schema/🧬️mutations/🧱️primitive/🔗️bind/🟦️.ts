/** 🔗️ `bind-primitive-material` wire twin: the flat `Apply` payload `GltfBindPrimitiveMaterialPayload` and the phase wire `BindPrimitiveMaterialMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireBoolean, gltfWireIndex, gltfWireObject, gltfWireOptional, gltfWireRequired } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfBindPrimitiveMaterialPayload {
  mesh: bigint;
  primitive: bigint;
  material: bigint;
  restoring?: boolean;
}

export type BindPrimitiveMaterialMutation = GltfApplyPhase<GltfBindPrimitiveMaterialPayload>;

export const parseGltfBindPrimitiveMaterialPayload = gltfWireObject<GltfBindPrimitiveMaterialPayload>({ mesh: gltfWireRequired(gltfWireIndex), primitive: gltfWireRequired(gltfWireIndex), material: gltfWireRequired(gltfWireIndex), restoring: gltfWireOptional(gltfWireBoolean) });
export const parseBindPrimitiveMaterialMutation = gltfWireApplyPhase(parseGltfBindPrimitiveMaterialPayload);
