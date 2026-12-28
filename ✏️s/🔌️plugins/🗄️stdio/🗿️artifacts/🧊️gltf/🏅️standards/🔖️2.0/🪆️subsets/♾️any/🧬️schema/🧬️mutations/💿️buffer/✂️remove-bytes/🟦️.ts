/** ✂️ `remove-buffer-bytes` wire twin: the flat `Apply` payload `GltfRemoveBufferBytesPayload` and the phase wire `RemoveBufferBytesMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { gltfWireBoolean, gltfWireIndex, gltfWireNullable, gltfWireObject, gltfWireRequired, gltfWireString } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfRemoveBufferBytesPayload {
  buffer: bigint;
  byteLength: bigint;
  removeBufferView: boolean;
  uri: string | null;
}

export type RemoveBufferBytesMutation = GltfApplyPhase<GltfRemoveBufferBytesPayload>;

export const parseGltfRemoveBufferBytesPayload = gltfWireObject<GltfRemoveBufferBytesPayload>({ buffer: gltfWireRequired(gltfWireIndex), byteLength: gltfWireRequired(gltfWireIndex), removeBufferView: gltfWireRequired(gltfWireBoolean), uri: gltfWireRequired(gltfWireNullable(gltfWireString)) });
export const parseRemoveBufferBytesMutation = gltfWireApplyPhase(parseGltfRemoveBufferBytesPayload);
