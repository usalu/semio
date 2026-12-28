import type {Binary64} from "@semio-tech/framework/value/ieee754";
/** ✂️ `change-material-alpha-cutoff` wire twin: the flat `Apply` payload `GltfChangeMaterialAlphaCutoffPayload` and the phase wire `ChangeMaterialAlphaCutoffMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireIndex, gltfWireNumber, gltfWireObject, gltfWireRequired } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfChangeMaterialAlphaCutoffPayload {
  material: bigint;
  value: Binary64;
}

export type ChangeMaterialAlphaCutoffMutation = GltfApplyPhase<GltfChangeMaterialAlphaCutoffPayload>;

export const parseGltfChangeMaterialAlphaCutoffPayload = gltfWireObject<GltfChangeMaterialAlphaCutoffPayload>({ material: gltfWireRequired(gltfWireIndex), value: gltfWireRequired(gltfWireNumber) });
export const parseChangeMaterialAlphaCutoffMutation = gltfWireApplyPhase(parseGltfChangeMaterialAlphaCutoffPayload);
