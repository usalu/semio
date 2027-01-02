import { BufferAttribute, BufferGeometry, Vector3, type Mesh } from "three";
import { prepareSurfaceBvh, type PreparedSurfaceIndex } from "./surface-bvh-proof.ts";

type Options = { signal: AbortSignal; chunk: number; maximumBytes: number; poseRevision: () => number; consumerRevision: () => number; yieldStep: () => Promise<void>; progress?: (phase: "sampling" | "building", completed: number, total: number) => void; maximumResultBytes?: number; workerFactory?: () => Worker };
type SampledIndex = PreparedSurfaceIndex & { readonly retainedBytes: number };

/** 📏️ Counts candidate and transfer arrays before any allocation. */
export function estimateSampledSurfaceBytes(sourceMesh: object): number {
  const source = (sourceMesh as Mesh).geometry;
  if (!source) throw new Error("unsupported geometry");
  const position = source.getAttribute("position"), index = source.getIndex();
  if (!position || position.itemSize !== 3 || !Number.isSafeInteger(position.count)) throw new Error("unsupported position");
  const vertices = position.count, corners = index?.count ?? vertices;
  const uv = source.getAttribute("uv"), uv1 = source.getAttribute("uv1"), normal = source.getAttribute("normal");
  if (!Number.isSafeInteger(corners) || corners % 3 || vertices === 0 || (uv && uv.count !== vertices) || (uv1 && uv1.count !== vertices) || (normal && normal.count !== vertices)) throw new Error("unsupported geometry");
  const bytes = vertices * (24 + (uv ? 8 : 0) + (uv1 ? 8 : 0) + (normal ? 12 : 0)) + corners * 8;
  if (!Number.isSafeInteger(bytes)) throw new Error("byte budget");
  return bytes;
}

/** 🧪️ Samples one held pose in bounded slices under explicit source and owner revisions. */
export async function prepareSampledSurfaceBvh(sourceMesh: object, options: Options): Promise<SampledIndex> {
  const mesh = sourceMesh as Mesh;
  const { signal, chunk, maximumBytes, poseRevision, consumerRevision, yieldStep } = options;
  if (!Number.isSafeInteger(chunk) || chunk < 1 || !Number.isSafeInteger(maximumBytes) || maximumBytes < 0) throw new Error("invalid budget");
  signal.throwIfAborted();
  const source = mesh.geometry, position = source.getAttribute("position"), index = source.getIndex();
  const uv = source.getAttribute("uv"), uv1 = source.getAttribute("uv1"), normal = source.getAttribute("normal");
  if (!position || position.itemSize !== 3 || !Number.isSafeInteger(position.count)) throw new Error("unsupported position");
  const vertices = position.count, corners = index?.count ?? vertices;
  if (!Number.isSafeInteger(corners) || corners % 3 || vertices === 0 || (uv && uv.count !== vertices) || (uv1 && uv1.count !== vertices) || (normal && normal.count !== vertices)) throw new Error("unsupported geometry");
  const bytes = estimateSampledSurfaceBytes(mesh);
  if (bytes > maximumBytes) throw new Error("byte budget");
  const groups = source.groups.map(group => [group.start, group.count, group.materialIndex] as const);
  const range = [source.drawRange.start, source.drawRange.count] as const;
  const signature = JSON.stringify([groups, range]);
  const pose = poseRevision(), consumer = consumerRevision(), morphRelative = source.morphTargetsRelative;
  const attributes = Object.entries(source.attributes).map(([name, attribute]) => ({ name, attribute, data: "data" in attribute ? attribute.data : null, version: "data" in attribute ? attribute.data.version : attribute.version, array: "data" in attribute ? attribute.data.array : attribute.array, count: attribute.count, itemSize: attribute.itemSize }));
  const morphs = Object.entries(source.morphAttributes).flatMap(([name, list]) => (list ?? []).map((attribute, slot) => ({ name, slot, attribute, data: "data" in attribute ? attribute.data : null, version: "data" in attribute ? attribute.data.version : attribute.version, array: "data" in attribute ? attribute.data.array : attribute.array, count: attribute.count, itemSize: attribute.itemSize })));
  const indexVersion = index?.version, indexArray = index?.array, indexCount = index?.count;
  let disposed = false;
  const onDispose = () => { disposed = true; };
  source.addEventListener("dispose", onDispose);
  const current = () => {
    signal.throwIfAborted();
    if (disposed || mesh.geometry !== source || poseRevision() !== pose || consumerRevision() !== consumer || source.getIndex() !== index || index?.version !== indexVersion || index?.array !== indexArray || index?.count !== indexCount || source.morphTargetsRelative !== morphRelative || JSON.stringify([source.groups.map(group => [group.start, group.count, group.materialIndex]), [source.drawRange.start, source.drawRange.count]]) !== signature || Object.keys(source.attributes).length !== attributes.length || attributes.some(row => { const attribute = source.getAttribute(row.name); return attribute !== row.attribute || (row.data ? !("data" in attribute) || attribute.data !== row.data || attribute.data.version !== row.version || attribute.data.array !== row.array : ("data" in attribute ? attribute.data.version : attribute.version) !== row.version || attribute.array !== row.array) || attribute.count !== row.count || attribute.itemSize !== row.itemSize; }) || morphs.some(row => { const attribute = source.morphAttributes[row.name as keyof typeof source.morphAttributes]?.[row.slot]; return attribute !== row.attribute || (row.data ? !("data" in attribute) || attribute.data !== row.data || attribute.data.version !== row.version || attribute.data.array !== row.array : ("data" in attribute ? attribute.data.version : attribute.version) !== row.version || attribute.array !== row.array) || attribute.count !== row.count || attribute.itemSize !== row.itemSize; }) || Object.values(source.morphAttributes).reduce((total, list) => total + (list?.length ?? 0), 0) !== morphs.length) throw new Error("stale geometry or owner");
  };
  const verticesOut = new Float32Array(vertices * 3), uvOut = uv ? new Float32Array(vertices * 2) : null, normalOut = normal ? new Float32Array(vertices * 3) : null, uv1Out = uv1 ? new Float32Array(vertices * 2) : null;
  const indices = new Uint32Array(corners), transferPositions = new Float32Array(vertices * 3), transferIndices = new Uint32Array(corners), point = new Vector3();
  let retained = false;
  let result: PreparedSurfaceIndex | null = null;
  const prepared = new BufferGeometry();
  const retirePrepared = () => { prepared.dispose(); for (const name of Object.keys(prepared.attributes)) prepared.deleteAttribute(name); prepared.setIndex(null); };
  try {
    current();
    for (let start = 0; start < Math.max(vertices, corners); start += chunk) {
      current();
      for (let i = start; i < Math.min(vertices, start + chunk); i++) {
        mesh.getVertexPosition(i, point).toArray(verticesOut, i * 3);
        point.toArray(transferPositions, i * 3);
        if (uvOut) { uvOut[i * 2] = uv!.getX(i); uvOut[i * 2 + 1] = uv!.getY(i); }
        if (uv1Out) { uv1Out[i * 2] = uv1!.getX(i); uv1Out[i * 2 + 1] = uv1!.getY(i); }
        if (normalOut) { normalOut[i * 3] = normal!.getX(i); normalOut[i * 3 + 1] = normal!.getY(i); normalOut[i * 3 + 2] = normal!.getZ(i); }
      }
      for (let i = start; i < Math.min(corners, start + chunk); i++) {
        const value = index ? index.getX(i) : i;
        if (!Number.isSafeInteger(value) || value < 0 || value >= vertices) throw new Error("invalid index");
        indices[i] = value;
        transferIndices[i] = value;
      }
      current();
      options.progress?.("sampling", Math.min(Math.max(vertices, corners), start + chunk), Math.max(vertices, corners));
      current();
      await yieldStep();
      current();
    }
    prepared.setAttribute("position", new BufferAttribute(verticesOut, 3));
    if (uvOut) prepared.setAttribute("uv", new BufferAttribute(uvOut, 2));
    if (uv1Out) prepared.setAttribute("uv1", new BufferAttribute(uv1Out, 2));
    if (normalOut) prepared.setAttribute("normal", new BufferAttribute(normalOut, 3));
    prepared.setIndex(new BufferAttribute(indices, 1));
    for (const [start, count, material] of groups) prepared.addGroup(start, count, material);
    prepared.setDrawRange(...range);
    options.progress?.("building", 0, 1);
    current();
    result = await prepareSurfaceBvh(prepared, signal, options.workerFactory, { positions: transferPositions, indices: transferIndices }, options.maximumResultBytes);
    current();
    options.progress?.("building", 1, 1);
    current();
    const retainedBytes = verticesOut.byteLength + indices.byteLength + (uvOut?.byteLength ?? 0) + (uv1Out?.byteLength ?? 0) + (normalOut?.byteLength ?? 0) + result.workerBytes;
    retained = true;
    return { workerBytes: result.workerBytes, retainedBytes, cast(query) { if (!retained) throw new Error("retired index"); current(); return result!.cast(query); }, dispose() { if (!retained) return; retained = false; result?.dispose(); result = null; source.removeEventListener("dispose", onDispose); retirePrepared(); } };
  } finally {
    if (!retained) { result?.dispose(); source.removeEventListener("dispose", onDispose); retirePrepared(); }
  }
}
