/** 📎️ `append-buffer-bytes` wire twin: the flat `Apply` payload `GltfAppendBufferBytesPayload` and the phase wire `AppendBufferBytesMutation`, exactly as `./🦀️.rs` writes them.
 * @see ./🧬️schema/🔣️.json */
import { type GltfBufferView, gltfWireIndex, gltfWireNullable, gltfWireObject, gltfWireRequired, gltfWireString, parseGltfBufferView } from "../../../📸️snapshot/🟦️.ts";
import { type GltfApplyPhase, gltfWireApplyPhase } from "../../../🔺️diff/🟦️.ts";

export interface GltfAppendBufferBytesPayload {
  buffer: bigint;
  data: string;
  bufferView: GltfBufferView | null;
}

export type AppendBufferBytesMutation = GltfApplyPhase<GltfAppendBufferBytesPayload>;

export const parseGltfAppendBufferBytesPayload = gltfWireObject<GltfAppendBufferBytesPayload>({ buffer: gltfWireRequired(gltfWireIndex), data: gltfWireRequired(gltfWireString), bufferView: gltfWireRequired(gltfWireNullable(parseGltfBufferView)) });
export const parseAppendBufferBytesMutation = gltfWireApplyPhase(parseGltfAppendBufferBytesPayload);
