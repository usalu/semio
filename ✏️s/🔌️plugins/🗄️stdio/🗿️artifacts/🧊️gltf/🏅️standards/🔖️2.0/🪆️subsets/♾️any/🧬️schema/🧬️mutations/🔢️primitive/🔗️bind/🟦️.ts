/** 🔗️ `bind-primitive-indices` wire twin: the flat `Apply` payload `GltfBindPrimitiveIndicesPayload` and the phase wire `BindPrimitiveIndicesMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireBoolean, gltfWireIndex, gltfWireObject, gltfWireOptional, gltfWireRequired } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfBindPrimitiveIndicesPayload {
  mesh: bigint;
  primitive: bigint;
  accessor: bigint;
  restoring?: boolean;
}

export type BindPrimitiveIndicesMutation = GltfApplyPhase<GltfBindPrimitiveIndicesPayload>;

export const parseGltfBindPrimitiveIndicesPayload = gltfWireObject<GltfBindPrimitiveIndicesPayload>({ mesh: gltfWireRequired(gltfWireIndex), primitive: gltfWireRequired(gltfWireIndex), accessor: gltfWireRequired(gltfWireIndex), restoring: gltfWireOptional(gltfWireBoolean) });
export const parseBindPrimitiveIndicesMutation = gltfWireApplyPhase(parseGltfBindPrimitiveIndicesPayload);
