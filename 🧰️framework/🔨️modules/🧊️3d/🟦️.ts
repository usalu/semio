// #region 🧲️Header
/// <reference types="vite/client" />
/// <reference types="vitest/importMeta" />
/** 🧭️ `@semio-tech/framework-3d-js` — brep WASM bridge and mesh contracts. */
// #endregion 🧲️Header

// #region 📐️Contracts
export type Vec3 = readonly [number, number, number];

/** 🌀️ Edge curve geometry kinds (`line`, `arc`, `circle`, `ellipse`, `nurbs`). */
export type EdgeCurve =
  | { readonly kind: "line" }
  | { readonly kind: "arc"; readonly center: Vec3 }
  | { readonly kind: "circle"; readonly center: Vec3; readonly normal: Vec3; readonly radius: number }
  | {
      readonly kind: "ellipse";
      readonly center: Vec3;
      readonly normal: Vec3;
      readonly majorAxis: Vec3;
      readonly majorRadius: number;
      readonly minorRadius: number;
    }
  | {
      readonly kind: "nurbs";
      readonly poles: readonly Vec3[];
      readonly degree: number;
      readonly through?: boolean;
      readonly weights?: readonly number[];
      readonly knots?: readonly number[];
      readonly multiplicities?: readonly number[];
      readonly periodic?: boolean;
      readonly rational?: boolean;
    };

/** 🔵️ Plane frame for a circular arc through `start` and `end` about `center` (CCW in `u×v`). */
export interface ArcPlaneFrame {
  readonly center: Vec3;
  readonly radius: number;
  readonly normal: Vec3;
  readonly u: Vec3;
  readonly v: Vec3;
}

// #region 🧱️kernelGeometry
/** 🧱️ Kernel-private brep document (use `Object` / `Model` in framework code). */
export namespace kernelGeometry {
  export type AnchorRef = string & { readonly __brand: "AnchorRef" };
  export type VertexRef = string & { readonly __brand: "VertexRef" };
  export type EdgeRef = string & { readonly __brand: "EdgeRef" };
  export type WireRef = string & { readonly __brand: "WireRef" };
  export type FaceRef = string & { readonly __brand: "FaceRef" };
  export type ShellRef = string & { readonly __brand: "ShellRef" };
  export type SolidRef = string & { readonly __brand: "SolidRef" };
  export type GeometryEntityKind = "anchor" | "vertex" | "edge" | "wire" | "face" | "shell" | "solid";
  export type EditableEntityKind = GeometryEntityKind;

  /** 🧱️ Kernel-private vertex payload (brepjs persistence; prefer `Object` at framework level). */
  export interface VertexRecord {
    readonly id: VertexRef;
    readonly position: Vec3;
  }

  export type AnchorAttachment =
    | { readonly kind: "vertex"; readonly id: VertexRef }
    | { readonly kind: "edge"; readonly id: EdgeRef; readonly t: number }
    | { readonly kind: "wire"; readonly id: WireRef; readonly t: number }
    | { readonly kind: "face"; readonly id: FaceRef; readonly u: number; readonly v: number }
    | { readonly kind: "solid"; readonly id: SolidRef; readonly u: number; readonly v: number; readonly w: number };

  /** 🧱️ Anchor payload: parametric point attached to kernel geometry. */
  export interface AnchorRecord {
    readonly id: AnchorRef;
    readonly position: Vec3;
    readonly attachment: AnchorAttachment;
  }

  /** 🧱️ Edge payload: two boundary vertices; optional `curve`. */
  export interface EdgeRecord {
    readonly id: EdgeRef;
    readonly vertexIds: readonly VertexRef[];
    readonly curve?: EdgeCurve;
  }

  /** 🧱️ Wire payload: ordered boundary edges. */
  export interface WireRecord {
    readonly id: WireRef;
    readonly edgeIds: readonly EdgeRef[];
  }

  /** 🌊️ Face-support geometry (`plane`, `cylinder`, `cone`, `sphere`, `torus`, `nurbs`). */
  export type FaceSurface =
    | { readonly kind: "plane"; readonly origin: Vec3; readonly normal: Vec3 }
    | { readonly kind: "cylinder"; readonly origin: Vec3; readonly axis: Vec3; readonly radius: number }
    | { readonly kind: "sphere"; readonly center: Vec3; readonly radius: number }
    | { readonly kind: "cone"; readonly apex: Vec3; readonly axis: Vec3; readonly radius: number; readonly semiAngle: number }
    | {
        readonly kind: "nurbs";
        readonly poles: readonly (readonly Vec3[])[];
        readonly uDegree: number;
        readonly vDegree: number;
        readonly uKnots?: readonly number[];
        readonly vKnots?: readonly number[];
      };

  /** 🧱️ Face payload: trimming wires + optional underlying surface. */
  export interface FaceRecord {
    readonly id: FaceRef;
    readonly wireIds: readonly WireRef[];
    readonly surface?: FaceSurface;
  }

  /** 🧱️ Shell payload: connected faces. */
  export interface ShellRecord {
    readonly id: ShellRef;
    readonly faceIds: readonly FaceRef[];
  }

  /** 🧊️ Analytic brepjs solid primitive (`box`, `sphere`, `cylinder`, `cone`). */
  export type SolidPrimitive =
    | { readonly kind: "box"; readonly cornerA: Vec3; readonly cornerB: Vec3; readonly height: number }
    | { readonly kind: "sphere"; readonly center: Vec3; readonly radius: number }
    | { readonly kind: "cylinder"; readonly base: Vec3; readonly axis: Vec3; readonly radius: number; readonly height: number }
    | { readonly kind: "cone"; readonly base: Vec3; readonly axis: Vec3; readonly radius: number; readonly height: number; readonly radiusTop?: number };

  /** 🧱️ Solid payload: closed shells and/or analytic primitive. */
  export interface SolidRecord {
    readonly id: SolidRef;
    readonly shellIds: readonly ShellRef[];
    readonly solid?: SolidPrimitive;
  }

  export interface KernelGeometryJson {
    readonly anchors: readonly AnchorRecord[];
    readonly vertices: readonly VertexRecord[];
    readonly edges: readonly EdgeRecord[];
    readonly wires: readonly WireRecord[];
    readonly faces: readonly FaceRecord[];
    readonly shells: readonly ShellRecord[];
    readonly solids: readonly SolidRecord[];
  }
}
export const kernelGeometry = { solidRef: (id: string): kernelGeometry.SolidRef => id as kernelGeometry.SolidRef };
// #endregion 🧱️kernelGeometry

export const solidRef = kernelGeometry.solidRef;

export type GeometryRef = string & { readonly __brand: "GeometryRef" };
export type GeometryKind = "vertex" | "edge" | "wire" | "face" | "shell" | "solid" | "compound";

/** 🧩️ Triangle index range for one B-Rep face (Three.js `addGroup`). */
export interface FaceGroup {
  readonly start: number;
  readonly count: number;
  readonly entityId: kernelGeometry.FaceRef;
}

/** 🧩️ Line index range for one B-Rep edge (Three.js edge pick). */
export interface EdgeGroup {
  readonly start: number;
  readonly count: number;
  readonly entityId: kernelGeometry.EdgeRef;
}

/** 📍️ Original topology vertex range in the preview point buffer. */
export interface VertexGroup {
  readonly start: number;
  readonly count: number;
  readonly entityId: kernelGeometry.VertexRef;
}

/** 🧩️ Face metadata for kernel→renderer picking and tooltips. */
export interface FaceInfo {
  readonly entityId: kernelGeometry.FaceRef;
  readonly surfaceType: string;
  readonly area: number;
  readonly normal: readonly [number, number, number];
}

/** 🧩️ Edge metadata for kernel→renderer picking and tooltips. */
export interface EdgeInfo {
  readonly entityId: kernelGeometry.EdgeRef;
  readonly curveType: string;
  readonly length: number;
}

/** 🖼️ Zero-copy tessellation payload (grouped buffers + B-Rep edge polylines). */
export interface MeshTransfer {
  readonly position: Float32Array;
  readonly normal: Float32Array;
  readonly index: Uint32Array;
  readonly edges: Float32Array;
  readonly points?: Float32Array;
  readonly vertexGroups?: readonly VertexGroup[];
  readonly faceGroups: readonly FaceGroup[];
  readonly edgeGroups: readonly EdgeGroup[];
  readonly faceInfos: readonly FaceInfo[];
  readonly edgeInfos: readonly EdgeInfo[];
  readonly color?: string;
}

/** 🖼️ Empty mesh transfer for stubs and missing solids. */
export function emptyMeshTransfer(): MeshTransfer {
  return {
    position: new Float32Array(0),
    normal: new Float32Array(0),
    index: new Uint32Array(0),
    edges: new Float32Array(0),
    points: new Float32Array(0),
    vertexGroups: [],
    faceGroups: [],
    edgeGroups: [],
    faceInfos: [],
    edgeInfos: [],
  };
}

export type Aabb = { readonly min: Vec3; readonly max: Vec3 };

export interface MeshGeometryData {
  readonly position: Float32Array;
  readonly normal: Float32Array;
  readonly index: Uint32Array;
  readonly edges: Float32Array;
  readonly points: Float32Array;
  readonly faceGroups: readonly { readonly start: number; readonly count: number }[];
  readonly faceIds: readonly number[];
  readonly vertexIds: readonly number[];
  readonly edgeIds: readonly number[];
  readonly componentReferences: Readonly<Record<string, readonly string[]>>;
}

function isFiniteBuffer(buf: Float32Array | Uint32Array | undefined): boolean {
  if (!buf || buf.length === 0) return true;
  for (const value of buf) {
    if (!Number.isFinite(value)) return false;
  }
  return true;
}

function hasCompleteComponentGroups(groups: readonly { readonly start: number; readonly count: number; readonly entityId: string }[], length: number, stride: number): boolean {
  if (!groups.length) return true;
  let next = 0;
  for (const group of groups) {
    if (!Number.isSafeInteger(group.start) || !Number.isSafeInteger(group.count) || group.start !== next || group.count <= 0 || group.start % stride || group.count % stride || typeof group.entityId !== "string" || !group.entityId.length) return false;
    let labelLength = 0;
    for (const _ of group.entityId) if (++labelLength > 128) return false;
    next += group.count;
    if (!Number.isSafeInteger(next) || next > length) return false;
  }
  return next === length;
}

export function isRenderableMeshTransfer(mesh: MeshTransfer): boolean {
  const hasTris = mesh.position.length > 0 && mesh.index.length > 0;
  const hasEdges = mesh.edges.length > 0;
  const hasPoints = (mesh.points?.length ?? 0) > 0;
  if (!hasTris && !hasEdges && !hasPoints) return false;
  if (hasTris) {
    if (mesh.position.length % 3 !== 0) return false;
    if (mesh.index.length % 3 !== 0) return false;
    if (mesh.normal.length !== mesh.position.length) return false;
    const vertexCount = mesh.position.length / 3;
    for (const value of mesh.index) {
      if (!Number.isFinite(value) || value < 0 || value >= vertexCount) return false;
    }
  }
  if (hasEdges && mesh.edges.length % 6 !== 0) return false;
  if (hasPoints && mesh.points!.length % 3 !== 0) return false;
  if (!hasCompleteComponentGroups(mesh.faceGroups, mesh.index.length, 3) || !hasCompleteComponentGroups(mesh.edgeGroups, mesh.edges.length / 6, 1) || !hasCompleteComponentGroups(mesh.vertexGroups ?? [], (mesh.points?.length ?? 0) / 3, 1)) return false;
  return isFiniteBuffer(mesh.position) && isFiniteBuffer(mesh.normal) && isFiniteBuffer(mesh.edges) && isFiniteBuffer(mesh.points);
}

export function meshTransferToGeometryData(data: MeshTransfer): MeshGeometryData {
  if (!isRenderableMeshTransfer(data)) {
    return { position: new Float32Array(0), normal: new Float32Array(0), index: new Uint32Array(0), edges: new Float32Array(0), points: new Float32Array(0), faceGroups: [], faceIds: [], vertexIds: [], edgeIds: [], componentReferences: {} };
  }
  const faceIds=Array<number>(data.index.length/3).fill(0),edgeIds=Array<number>(data.edges.length/6).fill(0);
  for (const [id,group] of data.faceGroups.entries()) for(let index=group.start/3;index<(group.start+group.count)/3;index+=1) faceIds[index]=id;
  for (const [id,group] of data.edgeGroups.entries()) for(let index=group.start;index<group.start+group.count;index+=1) edgeIds[index]=id;
  const groups = data.vertexGroups ?? [], points = data.points ?? new Float32Array(0);
  let position = data.position, normal = data.normal;
  const vertexIds: number[] = [];
  if (groups.length) {
    position = new Float32Array(data.position.length + points.length); position.set(data.position); position.set(points, data.position.length);
    normal = new Float32Array(position.length); normal.set(data.normal);
    for (let index = 0; index < data.position.length / 3; index += 1) vertexIds.push(0xffffffff);
    let next = 0;
    for (const [id, group] of groups.entries()) {
      const end = group.start + group.count;
      if (!Number.isSafeInteger(group.start) || !Number.isSafeInteger(group.count) || group.start !== next || group.count <= 0 || end > points.length / 3 || !group.entityId.length) return meshTransferToGeometryData(emptyMeshTransfer());
      for (let index = group.start; index < end; index += 1) vertexIds.push(id);
      next = end;
    }
    if (next !== points.length / 3) return meshTransferToGeometryData(emptyMeshTransfer());
  }
  return {
    position,
    normal,
    index: data.index,
    edges: data.edges,
    points: data.points ?? new Float32Array(0),
    faceGroups: data.faceGroups.map((group) => ({ start: group.start, count: group.count })),
    faceIds: data.faceGroups.length ? faceIds : [],
    edgeIds: data.edgeGroups.length ? edgeIds : [],
    vertexIds,
    componentReferences: {
      ...(groups.length ? {vertex:groups.map(group=>group.entityId)} : {}),
      ...(data.faceGroups.length ? {face:data.faceGroups.map(group=>group.entityId)} : {}),
      ...(data.edgeGroups.length ? {edge:data.edgeGroups.map(group=>group.entityId)} : {}),
    },
  };
}
// #endregion 📐️Contracts

// #region 🔌️WasmBridge
interface RawMeshTransfer {
  readonly position?: readonly number[];
  readonly normal?: readonly number[];
  readonly index?: readonly number[];
  readonly edges?: readonly number[];
  readonly points?: readonly number[];
  readonly vertex_groups?: readonly { readonly start: number; readonly count: number; readonly entity_id: string }[];
  readonly vertexGroups?: readonly { readonly start: number; readonly count: number; readonly entityId: string }[];
  readonly face_groups?: readonly { readonly start: number; readonly count: number; readonly entity_id: string }[];
  readonly faceGroups?: readonly { readonly start: number; readonly count: number; readonly entityId: string }[];
  readonly edge_groups?: readonly { readonly start: number; readonly count: number; readonly entity_id: string }[];
  readonly edgeGroups?: readonly { readonly start: number; readonly count: number; readonly entityId: string }[];
  readonly error?: string;
}

export interface BrepPreviewModule {
  readonly tessellate: (handle: string, tolerance: number) => string;
  readonly dispose: (handle: string) => void;
};

/** 📦️ Parses worker-tessellated preview mesh JSON into a mesh transfer. */
export function meshTransferFromPreviewPayload(value: unknown): MeshTransfer | null {
  if (!value || typeof value !== "object") return null;
  const raw = value as RawMeshTransfer;
  if (raw.error) return null;
  return rawMeshToTransfer(raw);
}

function rawMeshToTransfer(raw: RawMeshTransfer): MeshTransfer {
  return {
    position: new Float32Array(raw.position ?? []),
    normal: new Float32Array(raw.normal ?? []),
    index: new Uint32Array(raw.index ?? []),
    edges: new Float32Array(raw.edges ?? []),
    points: new Float32Array(raw.points ?? []),
    vertexGroups: (raw.vertexGroups ?? raw.vertex_groups ?? []).map(group => ({ start: group.start, count: group.count, entityId: ("entityId" in group ? group.entityId : group.entity_id) as kernelGeometry.VertexRef })),
    faceGroups: (raw.faceGroups ?? raw.face_groups ?? []).map((group) => ({
      start: group.start,
      count: group.count,
      entityId: ("entityId" in group ? group.entityId : group.entity_id) as kernelGeometry.FaceRef,
    })),
    edgeGroups: (raw.edgeGroups ?? raw.edge_groups ?? []).map((group) => ({
      start: group.start,
      count: group.count,
      entityId: ("entityId" in group ? group.entityId : group.entity_id) as kernelGeometry.EdgeRef,
    })),
    faceInfos: [],
    edgeInfos: [],
  };
}

/** 🔌️ Preview kernel backed by flow eval brep WASM tessellation. */
export interface BrepWasmBridge {
  tessellateGeometry(ref: GeometryRef, tolerance: number): Promise<MeshTransfer>;
  disposeGeometry(ref: GeometryRef): void;
}

export function createBrepWasmBridge(module: BrepPreviewModule): BrepWasmBridge {
  return {
    async tessellateGeometry(ref, tolerance) {
      const json = module.tessellate(ref, tolerance);
      const raw = JSON.parse(json) as RawMeshTransfer;
      if (raw.error) throw new Error(raw.error);
      return rawMeshToTransfer(raw);
    },
    disposeGeometry(ref) {
      module.dispose(ref);
    },
  };
}

/** 💾️ Serializes a {@link MeshTransfer} to OBJ text. */
export function meshTransferToObj(mesh: MeshTransfer): string {
  let out = "# mesh export\n";
  const vertexCount = mesh.position.length / 3;
  for (let i = 0; i < vertexCount; i += 1) {
    const base = i * 3;
    out += `v ${mesh.position[base]!} ${mesh.position[base + 1]!} ${mesh.position[base + 2]!}\n`;
  }
  for (let i = 0; i < mesh.index.length; i += 3) {
    out += `f ${mesh.index[i]! + 1} ${mesh.index[i + 1]! + 1} ${mesh.index[i + 2]! + 1}\n`;
  }
  return out;
}

function vec3Bounds(position: Float32Array): { min: [number, number, number]; max: [number, number, number] } {
  const min: [number, number, number] = [Infinity, Infinity, Infinity];
  const max: [number, number, number] = [-Infinity, -Infinity, -Infinity];
  for (let i = 0; i < position.length; i += 3) {
    for (let axis = 0; axis < 3; axis += 1) {
      const value = position[i + axis]!;
      if (value < min[axis]!) min[axis] = value;
      if (value > max[axis]!) max[axis] = value;
    }
  }
  return { min, max };
}

/** 💾️ Encodes a {@link MeshTransfer} as minimal GLB v2 bytes. */
export function meshTransferToGlb(mesh: MeshTransfer): Uint8Array {
  const positions = mesh.position;
  const indices = mesh.index;
  const { min, max } = vec3Bounds(positions);
  const vertexBytes = positions.byteLength;
  const indexBytes = indices.byteLength;
  const binLength = vertexBytes + indexBytes + ((vertexBytes + indexBytes) % 4 === 0 ? 0 : 4 - ((vertexBytes + indexBytes) % 4));
  const bin = new Uint8Array(binLength);
  bin.set(new Uint8Array(positions.buffer, positions.byteOffset, vertexBytes), 0);
  bin.set(new Uint8Array(indices.buffer, indices.byteOffset, indexBytes), vertexBytes);
  const gltf = {
    asset: { version: "2.0" },
    scene: 0,
    scenes: [{ nodes: [0] }],
    nodes: [{ mesh: 0 }],
    meshes: [{ primitives: [{ attributes: { POSITION: 0 }, indices: 1, mode: 4 }] }],
    buffers: [{ byteLength: binLength }],
    bufferViews: [
      { buffer: 0, byteOffset: 0, byteLength: vertexBytes, target: 34962 },
      { buffer: 0, byteOffset: vertexBytes, byteLength: indexBytes, target: 34963 },
    ],
    accessors: [
      { bufferView: 0, componentType: 5126, count: positions.length / 3, type: "VEC3", min, max },
      { bufferView: 1, componentType: 5125, count: indices.length, type: "SCALAR" },
    ],
  };
  const json = JSON.stringify(gltf);
  const jsonBytes = new TextEncoder().encode(json);
  const jsonPadding = (4 - (jsonBytes.length % 4)) % 4;
  const binPadding = (4 - (binLength % 4)) % 4;
  const totalLength = 12 + 8 + jsonBytes.length + jsonPadding + 8 + binLength + binPadding;
  const out = new Uint8Array(totalLength);
  const view = new DataView(out.buffer);
  view.setUint32(0, 0x46546c67, true);
  view.setUint32(4, 2, true);
  view.setUint32(8, totalLength, true);
  let offset = 12;
  view.setUint32(offset, jsonBytes.length + jsonPadding, true);
  offset += 4;
  view.setUint32(offset, 0x4e4f534a, true);
  offset += 4;
  out.set(jsonBytes, offset);
  offset += jsonBytes.length;
  for (let i = 0; i < jsonPadding; i += 1) out[offset++] = 0x20;
  view.setUint32(offset, binLength + binPadding, true);
  offset += 4;
  view.setUint32(offset, 0x004e4942, true);
  offset += 4;
  out.set(bin, offset);
  offset += binLength;
  for (let i = 0; i < binPadding; i += 1) out[offset++] = 0;
  return out;
}

/** 🔗️ Merges original buffers and preserves each component range and label. */
export function mergeMeshTransfers(meshes: readonly MeshTransfer[]): MeshTransfer {
  const positions: number[] = [], normals: number[] = [], indices: number[] = [], edges: number[] = [], points: number[] = [];
  const faceGroups: FaceGroup[] = [], edgeGroups: EdgeGroup[] = [], vertexGroups: VertexGroup[] = [];
  const faceInfos: FaceInfo[] = [], edgeInfos: EdgeInfo[] = [];
  for (const mesh of meshes) {
    const vertexBase = positions.length / 3, faceBase = indices.length, edgeBase = edges.length / 6, pointBase = points.length / 3;
    for (const value of mesh.position) positions.push(value);
    for (const value of mesh.normal) normals.push(value);
    for (const value of mesh.index) indices.push(value + vertexBase);
    for (const value of mesh.edges) edges.push(value);
    for (const value of mesh.points ?? []) points.push(value);
    for (const group of mesh.faceGroups) faceGroups.push({ ...group, start: group.start + faceBase });
    for (const group of mesh.edgeGroups) edgeGroups.push({ ...group, start: group.start + edgeBase });
    for (const group of mesh.vertexGroups ?? []) vertexGroups.push({ ...group, start: group.start + pointBase });
    for (const info of mesh.faceInfos) faceInfos.push(info);
    for (const info of mesh.edgeInfos) edgeInfos.push(info);
  }
  return { position: new Float32Array(positions), normal: new Float32Array(normals), index: new Uint32Array(indices), edges: new Float32Array(edges), points: new Float32Array(points), faceGroups, edgeGroups, vertexGroups, faceInfos, edgeInfos, color: meshes.length && meshes.every(mesh => mesh.color === meshes[0]!.color) ? meshes[0]!.color : undefined };
}
// #endregion 🔌️WasmBridge

// #region 🧪️Tests
if (import.meta.vitest) {
  const { registerTests1 } = await import("./🧪️tests/🧪️semio-tech-framework-3d-js/🟦️.ts");
  await registerTests1(import.meta.vitest, { isRenderableMeshTransfer, meshTransferToGeometryData, meshTransferFromPreviewPayload, mergeMeshTransfers }, { directory: import.meta.dirname, url: import.meta.url });
  const { registerAnalysisOracleTests } = await import("./🧪️tests/🧪️analysis-oracles/🟦️.ts");
  await registerAnalysisOracleTests(import.meta.vitest, { directory: import.meta.dirname, url: import.meta.url });
  const { registerBooleanDifferentialTests } = await import("./📐️brep/🛠️operations/🔀️boolean/🧪️tests/🔬️differential/🟦️.ts");
  await registerBooleanDifferentialTests(import.meta.vitest, { directory: import.meta.dirname, url: import.meta.url });
}
// #endregion 🧪️Tests
