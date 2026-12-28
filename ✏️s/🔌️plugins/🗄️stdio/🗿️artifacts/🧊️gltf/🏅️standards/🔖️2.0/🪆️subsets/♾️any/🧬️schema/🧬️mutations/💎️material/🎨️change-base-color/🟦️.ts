import type {Binary64} from "@semio-tech/framework/value/ieee754";
/** 🎨️ `change-material-base-color` wire twin: the flat `Apply` payload `GltfChangeMaterialBaseColorPayload` and the phase wire `ChangeMaterialBaseColorMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireBoolean, gltfWireIndex, gltfWireNumber, gltfWireObject, gltfWireRequired, gltfWireTuple } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfChangeMaterialBaseColorPayload {
  material: bigint;
  value: [Binary64, Binary64, Binary64, Binary64];
  prune: boolean;
}

export type ChangeMaterialBaseColorMutation = GltfApplyPhase<GltfChangeMaterialBaseColorPayload>;

export const parseGltfChangeMaterialBaseColorPayload = gltfWireObject<GltfChangeMaterialBaseColorPayload>({ material: gltfWireRequired(gltfWireIndex), value: gltfWireRequired(gltfWireTuple(gltfWireNumber, gltfWireNumber, gltfWireNumber, gltfWireNumber)), prune: gltfWireRequired(gltfWireBoolean) });
export const parseChangeMaterialBaseColorMutation = gltfWireApplyPhase(parseGltfChangeMaterialBaseColorPayload);
