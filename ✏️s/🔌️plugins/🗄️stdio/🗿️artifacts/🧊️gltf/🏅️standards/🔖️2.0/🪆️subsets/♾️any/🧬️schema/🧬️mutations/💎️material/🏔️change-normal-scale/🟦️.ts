import type {Binary64} from "@semio-tech/framework/value/ieee754";
/** 🏔️ `change-material-normal-scale` wire twin: the flat `Apply` payload `GltfChangeMaterialNormalScalePayload` and the phase wire `ChangeMaterialNormalScaleMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireIndex, gltfWireNumber, gltfWireObject, gltfWireRequired } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfChangeMaterialNormalScalePayload {
  material: bigint;
  value: Binary64;
}

export type ChangeMaterialNormalScaleMutation = GltfApplyPhase<GltfChangeMaterialNormalScalePayload>;

export const parseGltfChangeMaterialNormalScalePayload = gltfWireObject<GltfChangeMaterialNormalScalePayload>({ material: gltfWireRequired(gltfWireIndex), value: gltfWireRequired(gltfWireNumber) });
export const parseChangeMaterialNormalScaleMutation = gltfWireApplyPhase(parseGltfChangeMaterialNormalScalePayload);
