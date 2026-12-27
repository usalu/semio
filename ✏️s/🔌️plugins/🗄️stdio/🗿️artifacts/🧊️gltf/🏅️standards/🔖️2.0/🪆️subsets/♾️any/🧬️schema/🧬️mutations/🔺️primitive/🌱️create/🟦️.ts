/** 🌱️ `create-primitive` wire twin: the flat `Apply` payload `GltfCreatePrimitivePayload` and the phase wire `CreatePrimitiveMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireBoolean, gltfWireIndex, gltfWireObject, gltfWireOptional, gltfWireRequired, parseGltfPrimitive, type GltfPrimitive } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfCreatePrimitivePayload {
  mesh: bigint;
  position: bigint;
  primitive?: GltfPrimitive;
  restoring?: boolean;
}

export type CreatePrimitiveMutation = GltfApplyPhase<GltfCreatePrimitivePayload>;

export const parseGltfCreatePrimitivePayload = gltfWireObject<GltfCreatePrimitivePayload>({ mesh: gltfWireRequired(gltfWireIndex), position: gltfWireRequired(gltfWireIndex), primitive: gltfWireOptional(parseGltfPrimitive), restoring: gltfWireOptional(gltfWireBoolean) });
export const parseCreatePrimitiveMutation = gltfWireApplyPhase(parseGltfCreatePrimitivePayload);
