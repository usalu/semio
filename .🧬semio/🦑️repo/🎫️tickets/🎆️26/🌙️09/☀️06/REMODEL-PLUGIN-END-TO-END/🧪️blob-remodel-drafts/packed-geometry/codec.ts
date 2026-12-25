/** 📦️ Packed geometry: one mesh or cloud as one blob with 16-bit positions; see `schema.json`. */
export const PACKED_GEOMETRY_MEDIA_TYPE = "application/vnd.semio.packed-geometry";
const HEADER = 40;

/** 🧊️ The values of one packed mesh or cloud. */
export interface PackedGeometry {
  positions: Float32Array;
  colors?: Uint8Array;
  normals?: Int8Array;
  confidence?: Uint8Array;
  classification?: Uint8Array;
  indices?: Uint32Array;
}

const lengths = (flags: number, n: number) => [flags & 1 ? 3 * n : 0, flags & 2 ? 2 * n : 0, flags & 8 ? n : 0, flags & 16 ? n : 0];

/** 🗜️ The bytes of `geometry`, or `null` when a field does not match the vertex count or a value is not finite. */
export function packGeometry(geometry: PackedGeometry): Uint8Array | null {
  const { positions, colors, normals, confidence, classification, indices } = geometry;
  const n = positions.length / 3;
  const flags = (colors ? 1 : 0) | (normals ? 2 : 0) | (indices ? 4 : 0) | (confidence ? 8 : 0) | (classification ? 16 : 0);
  const fields = [colors, normals, confidence, classification];
  if (!Number.isInteger(n) || !positions.every(Number.isFinite) || lengths(flags, n).some((length, at) => (fields[at]?.length ?? 0) !== length)) return null;
  if (indices?.some((index) => index >= n)) return null;
  const end = HEADER + 6 * n + lengths(flags, n).reduce((sum, length) => sum + length, 0);
  const start = Math.ceil(end / 4) * 4;
  const bytes = new Uint8Array(start + 4 * (indices?.length ?? 0));
  const view = new DataView(bytes.buffer);
  bytes.set([83, 80, 71, 49]);
  [flags, n, indices?.length ?? 0].forEach((value, at) => view.setUint32(4 + 4 * at, value, true));
  const low = [0, 1, 2].map((axis) => (n ? Infinity : 0));
  const high = [0, 1, 2].map((axis) => (n ? -Infinity : 0));
  positions.forEach((value, at) => {
    low[at % 3] = Math.min(low[at % 3]!, value);
    high[at % 3] = Math.max(high[at % 3]!, value);
  });
  const step = low.map((value, axis) => Math.fround((high[axis]! - value) / 65535));
  [...low, ...step].forEach((value, at) => view.setFloat32(16 + 4 * at, value, true));
  positions.forEach((value, at) => view.setUint16(HEADER + 2 * at, step[at % 3] === 0 ? 0 : Math.min(65535, Math.round((value - low[at % 3]!) / step[at % 3]!)), true));
  let at = HEADER + 6 * n;
  for (const field of fields) {
    if (!field) continue;
    bytes.set(new Uint8Array(field.buffer, field.byteOffset, field.length), at);
    at += field.length;
  }
  indices?.forEach((value, index) => view.setUint32(start + 4 * index, value, true));
  return bytes;
}

/** 🔍️ The values of `bytes`, or `null` when they are not one whole packed geometry. */
export function unpackGeometry(bytes: Uint8Array): PackedGeometry | null {
  if (bytes.length < HEADER || String.fromCharCode(...bytes.subarray(0, 4)) !== "SPG1") return null;
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.length);
  const [flags, n, m] = [4, 8, 12].map((at) => view.getUint32(at, true)) as [number, number, number];
  if (flags > 31 || (!(flags & 4) && m !== 0)) return null;
  const fields = lengths(flags, n);
  const start = Math.ceil((HEADER + 6 * n + fields.reduce((sum, length) => sum + length, 0)) / 4) * 4;
  if (bytes.length !== start + 4 * m) return null;
  const low = [0, 1, 2].map((axis) => view.getFloat32(16 + 4 * axis, true));
  const step = [0, 1, 2].map((axis) => view.getFloat32(28 + 4 * axis, true));
  const positions = Float32Array.from({ length: 3 * n }, (_, at) => low[at % 3]! + view.getUint16(HEADER + 2 * at, true) * step[at % 3]!);
  let at = HEADER + 6 * n;
  const [colors, normals, confidence, classification] = fields.map((length, field) => {
    const part = bytes.slice(at, at + length);
    at += length;
    return flags & [1, 2, 8, 16][field]! ? part : undefined;
  });
  const indices = flags & 4 ? Uint32Array.from({ length: m }, (_, index) => view.getUint32(start + 4 * index, true)) : undefined;
  if (indices?.some((index) => index >= n)) return null;
  return { positions, colors, normals: normals && new Int8Array(normals.buffer), confidence, classification, indices };
}
