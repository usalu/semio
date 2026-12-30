/** 🧊️ Independently checks the downloaded GLB container and its nondegenerate indexed mesh. */
export function inspectGlb(bytes: Uint8Array): { vertices: number; indices: number; extent: number[] } {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const check = (condition: unknown, message: string): void => { if (!condition) throw new Error(`Invalid GLB: ${message}`); };
  check(bytes.length >= 28, "short header");
  check(view.getUint32(0, true) === 0x46546c67 && view.getUint32(4, true) === 2, "magic or version");
  check(view.getUint32(8, true) === bytes.length, "container length");
  const jsonLength = view.getUint32(12, true), binHeader = 20 + jsonLength;
  check(jsonLength % 4 === 0 && binHeader + 8 <= bytes.length && view.getUint32(16, true) === 0x4e4f534a, "JSON chunk");
  check(view.getUint32(binHeader + 4, true) === 0x004e4942, "BIN chunk type");
  const binLength = view.getUint32(binHeader, true), binStart = binHeader + 8;
  check(binLength % 4 === 0 && binStart + binLength === bytes.length, "BIN chunk length");
  const doc = JSON.parse(new TextDecoder().decode(bytes.subarray(20, binHeader)));
  check(doc.asset?.version === "2.0", "asset version");
  const primitive = doc.meshes?.[0]?.primitives?.[0];
  check(primitive && (primitive.mode === undefined || primitive.mode === 4), "triangle primitive");
  const positions = doc.accessors?.[primitive.attributes?.POSITION], indices = doc.accessors?.[primitive.indices];
  check(positions?.type === "VEC3" && positions.componentType === 5126 && positions.count >= 8, "positions");
  check(indices?.type === "SCALAR" && [5121, 5123, 5125].includes(indices.componentType) && indices.count >= 36 && indices.count % 3 === 0, "indices");
  const range = (accessor: any, width: number) => {
    const part = doc.bufferViews?.[accessor.bufferView];
    check(part && part.buffer === 0 && Number.isInteger(part.byteLength) && part.byteLength >= 0, "buffer view");
    const offset = (part.byteOffset ?? 0) + (accessor.byteOffset ?? 0), stride = part.byteStride ?? width;
    check(Number.isInteger(offset) && offset >= 0 && Number.isInteger(stride) && stride >= width && offset + (accessor.count - 1) * stride + width <= (part.byteOffset ?? 0) + part.byteLength && (part.byteOffset ?? 0) + part.byteLength <= binLength, "accessor range");
    return { offset: binStart + offset, stride };
  };
  const pos = range(positions, 12), width = indices.componentType === 5121 ? 1 : indices.componentType === 5123 ? 2 : 4, idx = range(indices, width);
  const low = [Infinity, Infinity, Infinity], high = [-Infinity, -Infinity, -Infinity];
  for (let i = 0; i < positions.count; i++) for (let axis = 0; axis < 3; axis++) {
    const value = view.getFloat32(pos.offset + i * pos.stride + axis * 4, true);
    check(Number.isFinite(value), "non-finite coordinate"); low[axis] = Math.min(low[axis]!, value); high[axis] = Math.max(high[axis]!, value);
  }
  check(low.every((value, axis) => value < high[axis]!), "degenerate box");
  for (let i = 0; i < indices.count; i++) {
    const at = idx.offset + i * idx.stride, value = width === 1 ? view.getUint8(at) : width === 2 ? view.getUint16(at, true) : view.getUint32(at, true);
    check(value < positions.count, "index outside positions");
  }
  return { vertices: positions.count, indices: indices.count, extent: high.map((value, axis) => value - low[axis]!) };
}
