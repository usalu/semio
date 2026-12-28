/** 🧊️ Verifies GLB v2 container framing without allocating or decoding the model. */
export function hasGlbFraming(bytes: Uint8Array): boolean {
  if (bytes.length < 24) return false;
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const json = 0x4e4f534a, bin = 0x004e4942;
  if (view.getUint32(0, true) !== 0x46546c67 || view.getUint32(4, true) !== 2 ||
      view.getUint32(8, true) !== bytes.length || view.getUint32(16, true) !== json) return false;
  const jsonSize = view.getUint32(12, true);
  if (!jsonSize || jsonSize % 4 !== 0 || jsonSize > bytes.length - 20) return false;
  let offset = 20 + jsonSize;
  let first = true;
  while (offset < bytes.length) {
    if (bytes.length - offset < 8) return false;
    const size = view.getUint32(offset, true), type = view.getUint32(offset + 4, true);
    if (size % 4 !== 0 || size > bytes.length - offset - 8 || type === json || (type === bin && !first)) return false;
    offset += size + 8;
    first = false;
  }
  return true;
}
