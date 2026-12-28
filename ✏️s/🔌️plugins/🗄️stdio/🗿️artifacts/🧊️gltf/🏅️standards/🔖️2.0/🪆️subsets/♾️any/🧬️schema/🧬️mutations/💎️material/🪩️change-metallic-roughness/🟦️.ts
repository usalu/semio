import type {Binary64} from "@semio-tech/framework/value/ieee754";
/** 🪩️ `change-material-metallic-roughness` wire twin: the flat `Apply` payload `GltfChangeMaterialMetallicRoughnessPayload` and the phase wire `ChangeMaterialMetallicRoughnessMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireBoolean, gltfWireIndex, gltfWireNumber, gltfWireObject, gltfWireRequired } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfChangeMaterialMetallicRoughnessPayload {
  material: bigint;
  metallic: Binary64;
  roughness: Binary64;
  prune: boolean;
}

export type ChangeMaterialMetallicRoughnessMutation = GltfApplyPhase<GltfChangeMaterialMetallicRoughnessPayload>;

export const parseGltfChangeMaterialMetallicRoughnessPayload = gltfWireObject<GltfChangeMaterialMetallicRoughnessPayload>({ material: gltfWireRequired(gltfWireIndex), metallic: gltfWireRequired(gltfWireNumber), roughness: gltfWireRequired(gltfWireNumber), prune: gltfWireRequired(gltfWireBoolean) });
export const parseChangeMaterialMetallicRoughnessMutation = gltfWireApplyPhase(parseGltfChangeMaterialMetallicRoughnessPayload);
