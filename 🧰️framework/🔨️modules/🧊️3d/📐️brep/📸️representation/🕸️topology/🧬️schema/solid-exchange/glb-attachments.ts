export const GLB_BREP_TOPOLOGY_EXTENSION = "SEMIO_brep_topology";
export const GLB_BREP_SOURCE_EXTENSION = "SEMIO_brep";
export const MAX_BREP_TOPOLOGY_BYTES = 256 * 1024;
export const MAX_BREP_ASSEMBLY_ATTACHMENT_BYTES = 64 * 1024 * 1024;

const MAX_BREP_SOURCE_PACK_BYTES = 4 * 1024 * 1024;
const MAX_BREP_SOURCE_ID_BYTES = 1024;
const BREP_SOURCE_HEADER_BYTES = 13;
export const MAX_BREP_SOURCE_PREFIX_BYTES = BREP_SOURCE_HEADER_BYTES + MAX_BREP_SOURCE_ID_BYTES;
export const MAX_BREP_SOURCE_BYTES = MAX_BREP_SOURCE_PREFIX_BYTES + MAX_BREP_SOURCE_PACK_BYTES;

/** 📦️ Recognizes the bounded envelope of an attached native source Pack without treating it as drawing topology. */
export function isBrepSourceCarrier(bytes: Uint8Array, extent = bytes.byteLength): boolean {
  if (bytes[0] !== 0x53 || bytes[1] !== 0x42 || bytes[2] !== 0x52 || bytes[3] !== 0x50) return false;
  const validCode = (code: number | undefined) => code === 1 || code === 2;
  if (bytes.byteLength < BREP_SOURCE_HEADER_BYTES || bytes[4] !== 1 || !validCode(bytes[5]) || !validCode(bytes[6])) {
    throw new Error("GLB BRep source carrier has an invalid header");
  }
  const header = new DataView(bytes.buffer, bytes.byteOffset, BREP_SOURCE_HEADER_BYTES);
  const sourceIdBytes = header.getUint16(7, true), packBytes = header.getUint32(9, true);
  const packStart = BREP_SOURCE_HEADER_BYTES + sourceIdBytes;
  if (!Number.isSafeInteger(extent) || bytes.byteLength > extent || bytes.byteLength < packStart ||
      sourceIdBytes === 0 || sourceIdBytes > MAX_BREP_SOURCE_ID_BYTES || packBytes === 0 ||
      packBytes > MAX_BREP_SOURCE_PACK_BYTES || packStart + packBytes !== extent) {
    throw new Error("GLB BRep source carrier has an invalid extent");
  }
  const sourceId = new TextDecoder("utf-8", { fatal: true }).decode(bytes.subarray(BREP_SOURCE_HEADER_BYTES, packStart));
  if (!sourceId.trim() || [...sourceId].length > 256) throw new Error("GLB BRep source carrier has an invalid source ID");
  return true;
}

/** 📎️ Reads the single buffer view index of a present BRep glTF extension. */
export function brepAttachmentIndex(value: unknown): number | undefined {
  if (value === undefined) return;
  if (!value || typeof value !== "object" || Object.keys(value).length !== 1 || !("bufferView" in value)) {
    throw new Error("GLB BRep extension requires an embedded bufferView");
  }
  const index = value.bufferView;
  if (typeof index !== "number" || !Number.isInteger(index) || index < 0 || index > 0xffffffff) {
    throw new Error("GLB BRep extension requires an embedded bufferView");
  }
  return index;
}

type AttachmentRange = { readonly byteOffset: number; readonly byteLength: number };

/** 📎️ Reads the physical span of a plain attachment without invoking a geometry decoder. */
export function brepRawBufferView(value: unknown, maximum: number): (AttachmentRange & { readonly buffer: number }) | undefined {
  if (!value || typeof value !== "object" || Array.isArray(value) || "byteStride" in value) return;
  const { buffer, byteOffset, byteLength, extensions } = value as Record<string, unknown>;
  if (extensions !== undefined && (!extensions || typeof extensions !== "object" ||
      Array.isArray(extensions) || "EXT_meshopt_compression" in extensions)) return;
  const offset = byteOffset === undefined ? 0 : byteOffset;
  if (typeof buffer !== "number" || !Number.isSafeInteger(buffer) || buffer < 0 ||
      typeof offset !== "number" || !Number.isSafeInteger(offset) || offset < 0 ||
      typeof byteLength !== "number" || !Number.isSafeInteger(byteLength) || byteLength <= 0 || byteLength > maximum) return;
  return { buffer, byteOffset: offset, byteLength };
}

/** ↔️ Checks whether two validated attachment ranges in the same buffer intersect. */
export function brepAttachmentRangesOverlap(first: AttachmentRange, second: AttachmentRange): boolean {
  return first.byteOffset < second.byteOffset + second.byteLength && second.byteOffset < first.byteOffset + first.byteLength;
}
