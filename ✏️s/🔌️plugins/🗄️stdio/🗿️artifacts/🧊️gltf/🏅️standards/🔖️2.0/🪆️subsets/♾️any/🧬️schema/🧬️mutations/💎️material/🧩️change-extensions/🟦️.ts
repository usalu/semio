/** 🧩️ `change-material-extensions` wire twin: the flat `Apply` payload `GltfChangeMaterialExtensionsPayload` and the phase wire `ChangeMaterialExtensionsMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { type GltfJson, gltfWireIndex, gltfWireLiteral, gltfWireObject, gltfWireRequired, gltfWireTagged, parseGltfJson } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export type GltfDataPresence =
  | { state: "absent" }
  | { state: "present"; value: GltfJson };

export const parseGltfDataPresence = gltfWireTagged<GltfDataPresence, "state">("state", {
  absent: gltfWireObject<Extract<GltfDataPresence, { state: "absent" }>>({ state: gltfWireRequired(gltfWireLiteral("absent")) }),
  present: gltfWireObject<Extract<GltfDataPresence, { state: "present" }>>({ state: gltfWireRequired(gltfWireLiteral("present")), value: gltfWireRequired(parseGltfJson) }),
});

export interface GltfChangeMaterialExtensionsPayload {
  material: bigint;
  data: GltfDataPresence;
}

export type ChangeMaterialExtensionsMutation = GltfApplyPhase<GltfChangeMaterialExtensionsPayload>;

export const parseGltfChangeMaterialExtensionsPayload = gltfWireObject<GltfChangeMaterialExtensionsPayload>({ material: gltfWireRequired(gltfWireIndex), data: gltfWireRequired(parseGltfDataPresence) });
export const parseChangeMaterialExtensionsMutation = gltfWireApplyPhase(parseGltfChangeMaterialExtensionsPayload);
