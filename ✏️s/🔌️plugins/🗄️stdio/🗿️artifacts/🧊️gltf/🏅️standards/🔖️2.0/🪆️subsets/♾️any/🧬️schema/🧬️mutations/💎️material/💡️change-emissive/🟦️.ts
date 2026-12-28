import type {Binary64} from "@semio-tech/framework/value/ieee754";
/** 💡️ `change-material-emissive` wire twin: the flat `Apply` payload `GltfChangeMaterialEmissivePayload` and the phase wire `ChangeMaterialEmissiveMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireIndex, gltfWireNumber, gltfWireObject, gltfWireRequired, gltfWireTuple } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfChangeMaterialEmissivePayload {
  material: bigint;
  value: [Binary64, Binary64, Binary64];
}

export type ChangeMaterialEmissiveMutation = GltfApplyPhase<GltfChangeMaterialEmissivePayload>;

export const parseGltfChangeMaterialEmissivePayload = gltfWireObject<GltfChangeMaterialEmissivePayload>({ material: gltfWireRequired(gltfWireIndex), value: gltfWireRequired(gltfWireTuple(gltfWireNumber, gltfWireNumber, gltfWireNumber)) });
export const parseChangeMaterialEmissiveMutation = gltfWireApplyPhase(parseGltfChangeMaterialEmissivePayload);
