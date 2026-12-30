/** 📦️ Out-of-line mesh bodies: base64 little-endian `{ "f32" }` and `{ "u32" }` buffers decoded straight into typed
 * arrays. A body that only carries number arrays passes through untouched.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | mesh-render}; pinned by `🧫️fixtures/📦️mesh-body.json`.
 */
import { type WorldMeshData, type WorldMorphTarget } from "../../🔭️scene-schema/🟦️.ts";

type Base64Constructor = typeof Uint8Array & { readonly fromBase64?: (text: string) => Uint8Array };

/** 🔓️ The bytes of one base64 text, in a buffer of their own so any 4-byte view is aligned. */
export function decodeWorldBase64(text: string): Uint8Array {
  const native = (Uint8Array as Base64Constructor).fromBase64;
  if (native) return native.call(Uint8Array, text);
  const binary = atob(text);
  const bytes = new Uint8Array(binary.length);
  for (let index = 0; index < binary.length; index += 1) bytes[index] = binary.charCodeAt(index);
  return bytes;
}

function words<T extends Float32Array | Uint32Array>(text: string, view: new (buffer: ArrayBufferLike, offset: number, length: number) => T, invalid: T): T {
  try {
    const bytes = decodeWorldBase64(text);
    return bytes.byteLength % 4 ? invalid : new view(bytes.buffer, bytes.byteOffset, bytes.byteLength / 4);
  } catch {
    return invalid;
  }
}

type Encoded = { readonly f32?: unknown; readonly u32?: unknown };

const encodedKind = (value: unknown): "f32" | "u32" | null => {
  if (typeof value !== "object" || value === null || Array.isArray(value) || ArrayBuffer.isView(value)) return null;
  const { f32, u32 } = value as Encoded;
  return typeof f32 === "string" ? "f32" : typeof u32 === "string" ? "u32" : null;
};

function decodeBuffer(value: unknown): unknown {
  const kind = encodedKind(value);
  if (kind === "f32") return words((value as { f32: string }).f32, Float32Array, new Float32Array([Number.NaN]));
  if (kind === "u32") return words((value as { u32: string }).u32, Uint32Array, new Uint32Array([0xffff_ffff]));
  return value;
}

const BUFFER_MEMBERS = ["positions", "normals", "indices", "uvs", "colors", "tangents", "joints", "weights"] as const;
const DECODED = new WeakMap<object, WorldMeshData>();

/** 🧊️ One body with every base64 member as a typed array; decoded once per body object. */
export function decodeWorldMeshData(raw: WorldMeshData): WorldMeshData {
  if (typeof raw !== "object" || raw === null) return raw;
  const held = DECODED.get(raw);
  if (held) return held;
  const source = raw as unknown as Record<string, unknown>;
  const sets = source.uvSets as readonly unknown[] | undefined;
  const morphs = source.morphs as readonly Record<string, unknown>[] | undefined;
  const encoded = BUFFER_MEMBERS.some((member) => encodedKind(source[member]) !== null) || sets?.some((set) => encodedKind(set) !== null) === true || morphs?.some((morph) => encodedKind(morph.positions) !== null || encodedKind(morph.normals) !== null) === true;
  if (!encoded) return raw;
  const next: Record<string, unknown> = { ...source };
  for (const member of BUFFER_MEMBERS) if (source[member] !== undefined) next[member] = decodeBuffer(source[member]);
  if (sets) next.uvSets = sets.map(decodeBuffer);
  if (morphs) next.morphs = morphs.map((morph) => ({ ...(morph.positions === undefined ? {} : { positions: decodeBuffer(morph.positions) }), ...(morph.normals === undefined ? {} : { normals: decodeBuffer(morph.normals) }) }) as WorldMorphTarget);
  next.normals ??= [];
  if (next.indices === undefined) {
    const positions = next.positions as Float32Array | undefined;
    next.indices = Uint32Array.from({ length: (positions?.length ?? 0) / 3 }, (_unused, index) => index);
  }
  const data = next as unknown as WorldMeshData;
  DECODED.set(raw, data);
  DECODED.set(data, data);
  return data;
}

/** 🪞️ Whether two bodies draw the same vertex buffers: authored arrays share by identity, decoded buffers by value. */
export function sameWorldMeshGeometry(a: WorldMeshData | undefined, b: WorldMeshData | undefined): boolean {
  if (!a || !b) return false;
  if (a === b) return true;
  if (a.mode !== b.mode || a.heatmap !== b.heatmap) return false;
  const decoded = a.positions instanceof Float32Array && b.positions instanceof Float32Array;
  if (!decoded && a.positions !== b.positions) return false;
  const same = (x: ArrayLike<number> | undefined, y: ArrayLike<number> | undefined): boolean => {
    if (x === y) return true;
    if (!decoded || !x || !y || x.length !== y.length) return false;
    for (let index = 0; index < x.length; index += 1) if (x[index] !== y[index]) return false;
    return true;
  };
  const list = <T>(x: readonly T[] | undefined, y: readonly T[] | undefined, item: (p: T, q: T) => boolean): boolean => (x?.length ?? 0) === (y?.length ?? 0) && (x ?? []).every((value, index) => item(value, y![index]!));
  return BUFFER_MEMBERS.every((member) => same(a[member], b[member]))
    && list(a.uvSets, b.uvSets, same)
    && list(a.morphs, b.morphs, (p, q) => same(p.positions, q.positions) && same(p.normals, q.normals))
    && ([["faceIds"], ["vertexIds"], ["edgeIds"], ["edgePositions"], ["edgeVertexIds"]] as const).every(([member]) => same(a[member], b[member]))
    && JSON.stringify(a.attributes ?? null) === JSON.stringify(b.attributes ?? null);
}
