/** 📝️ `change-image` wire twin: the flat `Apply` payload `GltfChangeImagePayload` and the phase wire `ChangeImageMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireBoolean, gltfWireIndex, gltfWireNullable, gltfWireObject, gltfWireOptional, gltfWireRequired, gltfWireString } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfChangeImagePayload {
  image: bigint;
  name: string | null;
  mimeType: string | null;
  uri: string | null;
  bufferView: bigint | null;
  restoring?: boolean;
}

export type ChangeImageMutation = GltfApplyPhase<GltfChangeImagePayload>;

export const parseGltfChangeImagePayload = gltfWireObject<GltfChangeImagePayload>({ image: gltfWireRequired(gltfWireIndex), name: gltfWireRequired(gltfWireNullable(gltfWireString)), mimeType: gltfWireRequired(gltfWireNullable(gltfWireString)), uri: gltfWireRequired(gltfWireNullable(gltfWireString)), bufferView: gltfWireRequired(gltfWireNullable(gltfWireIndex)), restoring: gltfWireOptional(gltfWireBoolean) });
export const parseChangeImageMutation = gltfWireApplyPhase(parseGltfChangeImagePayload);
