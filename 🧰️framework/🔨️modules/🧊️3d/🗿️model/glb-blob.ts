/** 🧊️ Creates a GLB from its JSON and original immutable binary parts. */
export function writeGlbBlob(document: object, parts: readonly BlobPart[], maximumBytes = 0xffffffff): Blob {
  const size = parts.reduce((total, part) => {
    if (typeof part === "string") throw new TypeError("GLB binary parts must contain bytes");
    return total + (part instanceof Blob ? part.size : part.byteLength);
  }, 0);
  const json = new TextEncoder().encode(JSON.stringify(document));
  const head = Math.ceil(json.length / 4) * 4, body = Math.ceil(size / 4) * 4;
  const length = 20 + head + (body === 0 ? 0 : 8 + body);
  if (!Number.isSafeInteger(maximumBytes) || !Number.isSafeInteger(length) || length > Math.min(0xffffffff, maximumBytes)) throw new RangeError("GLB exceeds its byte limit");
  const prefix = new Uint8Array(20 + head + (body === 0 ? 0 : 8));
  const header = new DataView(prefix.buffer);
  header.setUint32(0, 0x46546c67, true);
  header.setUint32(4, 2, true);
  header.setUint32(8, length, true);
  header.setUint32(12, head, true);
  header.setUint32(16, 0x4e4f534a, true);
  prefix.fill(32, 20, 20 + head);
  prefix.set(json, 20);
  if (body === 0) return new Blob([prefix], { type: "model/gltf-binary" });
  header.setUint32(20 + head, body, true);
  header.setUint32(24 + head, 0x004e4942, true);
  const result = new Blob([prefix, ...parts, new Uint8Array(body - size)], { type: "model/gltf-binary" });
  if (result.size !== length) throw new Error("GLB binary parts did not retain their declared extent");
  return result;
}
