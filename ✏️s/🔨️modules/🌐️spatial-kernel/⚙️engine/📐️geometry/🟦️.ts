// #region 🧲️Header
/** 🌐️ Shared spatial model vocabulary and operations. */
import type { Vec3 } from "@semio-tech/framework-3d-js";
import { kernelGeometry } from "@semio-tech/framework-3d-js";

// #endregion 🧲️Header



// #region 📦️📐️geometry
// #region 🧮️Vec
// #endregion 🧮️Vec

// #region 🧱️kernelGeometry

//#region 📦️📐️geometry
//#region 🧱️Model
// #region 🧱️kernelGeometry

export type AnchorRef = kernelGeometry.AnchorRef;

export type VertexRef = kernelGeometry.VertexRef;

export type EdgeRef = kernelGeometry.EdgeRef;

export type WireRef = kernelGeometry.WireRef;

export type FaceRef = kernelGeometry.FaceRef;

export type ShellRef = kernelGeometry.ShellRef;

export type SolidRef = kernelGeometry.SolidRef;

type GeometryEntityKind = kernelGeometry.GeometryEntityKind;

export type EditableEntityKind = GeometryEntityKind;

/** 🧭️ Framework + brepjs sub-element selection kinds. */
export type ModelEntityKind = EditableEntityKind | "object" | "geometry" | "attribute";
// #endregion 🧱️kernelGeometry

export type VertexRecord = kernelGeometry.VertexRecord;

export type AnchorAttachment = kernelGeometry.AnchorAttachment;

export type AnchorRecord = kernelGeometry.AnchorRecord;

export type EdgeRecord = kernelGeometry.EdgeRecord;

export type WireRecord = kernelGeometry.WireRecord;

export type FaceSurface = kernelGeometry.FaceSurface;

export type FaceRecord = kernelGeometry.FaceRecord;

export type ShellRecord = kernelGeometry.ShellRecord;

export type SolidPrimitive = kernelGeometry.SolidPrimitive;

export type SolidRecord = kernelGeometry.SolidRecord;

export type KernelGeometryJson = kernelGeometry.KernelGeometryJson;

/** 🪪️ Opaque object id in a model. */
export type ObjectRef = string & { readonly __brand: "ObjectRef" };

/** 🪪️ Typology id referenced by objects and extension assets. */
export type TypologyRef = string & { readonly __brand: "TypologyRef" };

/** 📦️ Primitive refs owned by one object row. */
export type SpatialObjectPrimitives = Readonly<Record<string, string>>;

/** 📦️ Object instance row in a model (`typology` + kernel `primitives`). */
export interface SpatialObjectRecord {
  readonly id: ObjectRef;
  readonly typology: TypologyRef;
  readonly primitives: SpatialObjectPrimitives;
  readonly attributes?: Readonly<Record<string, unknown>>;
}

/** 🗺️ Serializable model (`spatial.model/v1`). */
export interface ModelJson {
  readonly schema: "spatial.model";
  readonly revision: number;
  readonly objects: readonly SpatialObjectRecord[];
  readonly geometry: KernelGeometryJson;
  readonly metadata?: readonly { readonly id: string; readonly fields: Readonly<Record<string, unknown>> }[];
}

export function recordsById<T extends { id: string }>(xs: readonly T[]): Record<string, T> {
  const o: Record<string, T> = {};
  for (const x of xs) o[x.id] = x;
  return o;
}

export function sortedRecordValues<T extends { id: string }>(bucket: Record<string, T>): T[] {
  return Object.keys(bucket)
    .sort()
    .map((k) => bucket[k]!);
}

export function sortedPrimitiveEntries(primitives: Record<string, unknown>): readonly (readonly [string, string])[] {
  return Object.entries(primitives)
    .filter((entry): entry is [string, string] => typeof entry[0] === "string" && typeof entry[1] === "string" && entry[0].length > 0)
    .sort(([left], [right]) => left.localeCompare(right));
}

export function normalizeSpatialObjectPrimitives(primitives: unknown): SpatialObjectPrimitives {
  return primitives && typeof primitives === "object" ? Object.fromEntries(sortedPrimitiveEntries(primitives as Record<string, unknown>)) : {};
}

export function readVec3FromUnknown(value: unknown): Vec3 | null {
  if (!Array.isArray(value) || value.length < 3) return null;
  const x = Number(value[0]);
  const y = Number(value[1]);
  const z = Number(value[2]);
  if (![x, y, z].every((n) => Number.isFinite(n))) return null;
  return [x, y, z];
}

/** #⃣ 128-bit FNV-1a digest of the UTF-8 bytes of `input` as 32 lowercase hex digits; twin of Rust `fnv1a_128_hex` (`cad` inference `primitive-hash`). */
export function fnv1a128Hex(input: string): string {
  const mask = (1n << 128n) - 1n;
  let hash = 0x6c62272e07bb014262b821756295c58dn;
  for (const byte of new TextEncoder().encode(input)) hash = ((hash ^ BigInt(byte)) * 0x0000000001000000000000000000013bn) & mask;
  return hash.toString(16).padStart(32, "0");
}

/** #⃣ Opaque content hash of one primitive, derived from its scalars and its child and referenced primitives' hashes, never from ids or attributes. */
export type GeometryPrimitiveHash = string & { readonly __brand: "GeometryPrimitiveHash" };

const TICKS_PER_UNIT = 1e9;
const MISSING_HASH = "~";

/** #⃣ Quantizes a scalar to an integer number of nanounits, the unit every hash is computed in. */
export function primitiveTicks(value: number): number {
  return Math.floor(value * TICKS_PER_UNIT + 0.5) + 0;
}

const ticksOf = (value: Vec3): string => `${primitiveTicks(value[0])},${primitiveTicks(value[1])},${primitiveTicks(value[2])}`;
const optionalTicks = (value: number | undefined): string => (value === undefined ? "-" : String(primitiveTicks(value)));
const optionalTriple = (value: Vec3 | undefined): string => (value === undefined ? "-" : ticksOf(value));

function canonicalScalars(value: unknown): unknown {
  if (typeof value === "number") return primitiveTicks(value);
  if (Array.isArray(value)) return value.map(canonicalScalars);
  if (value && typeof value === "object") return Object.fromEntries(Object.entries(value).sort(([left], [right]) => (left < right ? -1 : 1)).map(([key, entry]) => [key, canonicalScalars(entry)]));
  return value;
}

/** #⃣ Hashes canonical primitive payload bytes. */
export function hashPrimitivePayload(kind: string, payload: string): GeometryPrimitiveHash {
  return fnv1a128Hex(`${kind}|${payload}`) as GeometryPrimitiveHash;
}

/** #⃣ Hashes a vertex position (`cad/AGENTS.md` primitive hashing). */
export function hashVertexPosition(position: Vec3): GeometryPrimitiveHash {
  return hashPrimitivePayload("vertex", ticksOf(position));
}

function curveKey(curve: EdgeRecord["curve"]): string {
  if (!curve || curve.kind === "line") return "line";
  const row = curve as unknown as Readonly<Record<string, unknown>>;
  const poles = ((row.poles as readonly Vec3[] | undefined) ?? []).map(ticksOf).join("/");
  const extras = (["weights", "knots", "multiplicities"] as const).filter((key) => row[key] !== undefined).map((key) => `${key}=${JSON.stringify(canonicalScalars(row[key]))}`);
  return [curve.kind, optionalTriple(row.center as Vec3 | undefined), optionalTriple(row.normal as Vec3 | undefined), optionalTicks(row.radius as number | undefined), optionalTriple(row.majorAxis as Vec3 | undefined), optionalTicks(row.majorRadius as number | undefined), optionalTicks(row.minorRadius as number | undefined), poles, row.degree === undefined ? "-" : String(row.degree), String(row.through ?? false), "", ...extras].join(";");
}

const hashesOf = (ids: readonly string[], hashes: Readonly<Record<string, string>>): string[] => ids.map((id) => hashes[id] ?? MISSING_HASH);

/** #⃣ Hashes an edge from its curve scalars and its ordered vertex hashes. */
export function hashEdgeRecord(edge: EdgeRecord, vertexHashes: Readonly<Record<string, string>>): GeometryPrimitiveHash {
  return hashPrimitivePayload("edge", `${curveKey(edge.curve)}|${hashesOf(edge.vertexIds, vertexHashes).join(",")}`);
}

/** #⃣ Hashes a wire from its ordered edge hashes. */
export function hashWireRecord(wire: WireRecord, edgeHashes: Readonly<Record<string, string>>): GeometryPrimitiveHash {
  return hashPrimitivePayload("wire", hashesOf(wire.edgeIds, edgeHashes).join(","));
}

/** #⃣ Hashes a face from its surface scalars and its ordered wire hashes. */
export function hashFaceRecord(face: FaceRecord, wireHashes: Readonly<Record<string, string>>): GeometryPrimitiveHash {
  const surface = face.surface;
  const surfaceKey = !surface ? "none" : surface.kind === "plane" ? `plane;${ticksOf(surface.origin)};${ticksOf(surface.normal)}` : `${surface.kind};${JSON.stringify(canonicalScalars(surface))}`;
  return hashPrimitivePayload("face", `${surfaceKey}|${hashesOf(face.wireIds, wireHashes).join(",")}`);
}

/** #⃣ Hashes a shell from its sorted face hashes. */
export function hashShellRecord(shell: ShellRecord, faceHashes: Readonly<Record<string, string>>): GeometryPrimitiveHash {
  return hashPrimitivePayload("shell", hashesOf(shell.faceIds, faceHashes).sort().join(","));
}

/** #⃣ Hashes a solid from its sorted shell hashes and its analytic primitive scalars. */
export function hashSolidRecord(solid: SolidRecord, shellHashes: Readonly<Record<string, string>>): GeometryPrimitiveHash {
  const primitiveKey = solid.solid ? JSON.stringify(canonicalScalars(solid.solid)) : "none";
  return hashPrimitivePayload("solid", `${hashesOf(solid.shellIds, shellHashes).sort().join(",")}|${primitiveKey}`);
}

/** #⃣ Hashes an anchor from its position, attachment scalars and the hash of the primitive it is attached to. */
export function hashAnchorRecord(anchor: AnchorRecord, attachedHashes: Readonly<Record<string, string>>): GeometryPrimitiveHash {
  const { id, kind, ...parameters } = anchor.attachment;
  return hashPrimitivePayload("anchor", `${ticksOf(anchor.position)}|${kind}|${attachedHashes[id] ?? MISSING_HASH}|${JSON.stringify(canonicalScalars(parameters))}`);
}

/** #⃣ Per-primitive hashes for one model (`ModelSpace` geometry fingerprint). */
export type ModelPrimitiveHashes = Readonly<Partial<Record<KernelTopologyKind, Readonly<Record<string, GeometryPrimitiveHash>>>>>;

/** 🧱️ Standalone primitive kinds allowed on typology objects (`cad/AGENTS.md`). */
export type TypologyPrimitiveKind = "anchor" | "solid" | "surface" | "curve";

/** 🧬️ Kernel-private topology entity kinds (faces, wires, … are not standalone primitives). */
export type KernelTopologyKind = "anchor" | "vertex" | "edge" | "wire" | "face" | "shell" | "solid";

// #endregion 🧱️Model

// #endregion 📦️📐️geometry
//#endregion 🧱️kernelGeometry
//#endregion 📦️📐️geometry
