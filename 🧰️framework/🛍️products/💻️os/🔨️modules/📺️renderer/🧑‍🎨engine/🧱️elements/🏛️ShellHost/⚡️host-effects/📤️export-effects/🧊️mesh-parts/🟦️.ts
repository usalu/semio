/** 🧊️ Writes one mesh file from the parts list a block editor hands the host: each part is read the way the viewport reads it (a
 * byte file beside the document, a mesh the page publishes, or an inline glTF), posed in the Z-up world and written as GLB,
 * glTF, OBJ, STL, PLY or PNG. GLB, glTF and OBJ are Y-up in metres, STL Z-up millimetres, PLY and PNG Z-up metres. A PNG is
 * painted by the viewport's surface rule, light rig and outline rule.
 * @see https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html */
import { BufferAttribute, BufferGeometry, Color, EdgesGeometry, type MeshStandardMaterial } from "@semio-tech/ui-react";
import { modelGlbStepsV1 } from "../../../../🛠️ShellHelpers/🧊️model-file/🔄️conversion/🟦️.ts";
import { hasGlbFraming } from "../../../../../../../../../../🔨️modules/🧊️3d/🗿️model/glb-framing.ts";
import { writeGlbBlob } from "../../../../../../../../../../🔨️modules/🧊️3d/🗿️model/glb-blob.ts";
import { crc32 } from "../../../../../../../../../../🔨️modules/🗜️deflate/🎒️zip/🟦️.ts";
import { glbOutlineCreaseDegreesV1 } from "../../../../🌐️World3dHost/🎨️mesh-render/🪟️glb-bounds-and-styling/🟦️.ts";
import { worldGltfMaterialUnauthoredV1 } from "../../../../🌐️World3dHost/🧩️glb-surface/🎨️material/🟦️.ts";
import { world3dLightRigV1 } from "../../../../🌐️World3dHost/☀️lighting/🟦️.ts";

import { MeshPartFaultV1 } from "./📋️contract.ts";
import { meshSurfaceTexturesV1, type MeshSurfaceTextureV1, type MeshTextureDecoderV1 } from "./🖼️texture-pixels.ts";

export type MeshFormatV1 = "glb" | "gltf" | "obj" | "stl" | "ply" | "png";


type Vector = [number, number, number];
type Json = Record<string, any>;
export type MeshPartV1 = Readonly<{ name: string; url: string; translation: Vector; rotation: [number, number, number, number]; scale: Vector }>;
export type MeshPartsV1 = Readonly<{ format: MeshFormatV1; parts: readonly MeshPartV1[]; revision?: string }>;

const MEDIA: Readonly<Record<MeshFormatV1, string>> = { glb: "model/gltf-binary", gltf: "model/gltf+json", obj: "model/obj", stl: "model/stl", ply: "application/x-ply", png: "image/png" };
import { BREP_ASSEMBLY_EXTENSION, MAX_BREP_ASSEMBLY_PARTS, type BrepAssemblyPart } from "../../../../../../../../../../🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/glb-assembly.ts";
import { GLB_BREP_SOURCE_EXTENSION, GLB_BREP_TOPOLOGY_EXTENSION } from "../../../../../../../../../../🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/glb-attachments.ts";
import { readBrepAttachments } from "./📋️brep-assembly.ts";

const SLICE_MILLISECONDS = 16;
const BATCH = 4_096;
const STL_UNITS_PER_METRE = 1_000;

export function decodeMeshPartsV1(text: string): MeshPartsV1 {
  const plan = JSON.parse(text) as Json;
  const vector = (value: unknown, length: number) => Array.isArray(value) && value.length === length && value.every((entry) => Number.isFinite(entry));
  if (plan?.version !== 1 || !Object.hasOwn(MEDIA, plan.format) || !Array.isArray(plan.parts) || plan.parts.length === 0 ||
    !plan.parts.every((part: Json | null) => part !== null && typeof part.name === "string" && typeof part.url === "string" && vector(part.translation, 3) && vector(part.rotation, 4) && vector(part.scale, 3))) {
    throw new Error("mesh-parts.invalid-plan");
  }
  const { format, parts, revision } = plan;
  if (!parts.some((part: MeshPartV1) => part.url.startsWith("semio-blob:"))) return { format, parts };
  if (typeof revision !== "string" || !/^[a-f0-9]{64}$/.test(revision)) throw new Error("mesh-parts.revision-missing");
  return { format, parts, revision };
}

type Control = Readonly<{ signal: AbortSignal; progress: (completed: number, total: number) => void }>;
/** 🎨️ The theme's neutral surface and outline colours, as the viewport paints them. */
export type MeshPaintV1 = Readonly<{ surface: string; edge: string }>;
export type MeshPartsSourceV1 = Control & Readonly<{
  read: (url: string, signal: AbortSignal) => Promise<Uint8Array>;
  paint?: MeshPaintV1;
  readTexturePixels?: MeshTextureDecoderV1;
}>;

type Pace = (share: number) => Promise<void>;

function pacing({ signal, progress }: Control): Pace {
  let since = performance.now(), reported = 0;
  return async (share) => {
    signal.throwIfAborted();
    if (performance.now() - since < SLICE_MILLISECONDS) return;
    reported = Math.max(reported, Math.min(999, Math.round(share * 1_000)));
    progress(reported, 1_000);
    await new Promise<void>((resolve) => setTimeout(resolve, 0));
    signal.throwIfAborted();
    since = performance.now();
  };
}

//#region 🔖️Container
type Model = { document: Json; buffers: Uint8Array[] };

function decoded(uri: string): Uint8Array {
  const at = uri.indexOf(";base64,");
  if (!uri.startsWith("data:") || at < 0) throw new Error("mesh-parts.external-resource");
  const data = atob(uri.slice(at + 8));
  const bytes = new Uint8Array(data.length);
  for (let index = 0; index < data.length; index++) bytes[index] = data.charCodeAt(index);
  return bytes;
}

const isGlb = (bytes: Uint8Array): boolean => bytes.length >= 20 && new DataView(bytes.buffer, bytes.byteOffset).getUint32(0, true) === 0x46546c67;

function model(bytes: Uint8Array, allowMeshoptFallback = false): Model {
  let json = bytes, binary: Uint8Array | undefined;
  if (isGlb(bytes)) {
    const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
    const length = view.getUint32(12, true);
    if (view.getUint32(8, true) !== bytes.length || 20 + length > bytes.length) throw new Error("mesh-parts.damaged-glb");
    json = bytes.subarray(20, 20 + length);
    if (20 + length < bytes.length) binary = bytes.subarray(28 + length, 28 + length + view.getUint32(20 + length, true));
  }
  const document = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(json)) as Json;
  const buffers = ((document.buffers ?? []) as Json[]).map((buffer, index) => {
    const data = buffer.uri === undefined ? (index === 0 ? binary : undefined) : decoded(buffer.uri);
    if (data === undefined && allowMeshoptFallback && buffer.uri === undefined && document.extensionsRequired?.includes("EXT_meshopt_compression") && document.bufferViews?.some((view: Json) => view.extensions?.EXT_meshopt_compression)) return new Uint8Array();
    if (data === undefined || data.length < buffer.byteLength) throw new Error("mesh-parts.missing-buffer");
    return data.subarray(0, buffer.byteLength);
  });
  return { document, buffers };
}

const MAXIMUM_MESHOPT_DECODED_BYTES = 64 * 1024 * 1024;

async function normalizeMeshopt(models: readonly Model[], parts: readonly MeshPartV1[], signal: AbortSignal, pace: Pace): Promise<void> {
  const pending: { model: Model; part: MeshPartV1; view: Json; compressed: Json; source: Uint8Array; size: number }[] = [];
  let total = 0;
  for (const [modelIndex, model] of models.entries()) for (const view of model.document.bufferViews ?? []) {
    const compressed = view.extensions?.EXT_meshopt_compression;
    if (!compressed) continue;
    const size = compressed.count * compressed.byteStride;
    const buffer = model.buffers[compressed.buffer], offset = compressed.byteOffset ?? 0, length = compressed.byteLength;
    if (!Number.isSafeInteger(size) || size <= 0 || !Number.isSafeInteger(offset) || offset < 0 || !Number.isSafeInteger(length) || length <= 0 || !buffer || offset > buffer.length - length) throw new MeshPartFaultV1(parts[modelIndex]!.name, new Error("mesh-parts.compressed"));
    total += size;
    if (total > MAXIMUM_MESHOPT_DECODED_BYTES) throw new MeshPartFaultV1(parts[modelIndex]!.name, new Error("mesh-parts.compressed-extent"));
    pending.push({ model, part: parts[modelIndex]!, view, compressed, source: buffer.subarray(offset, offset + length), size });
  }
  if (!pending.length) return;
  signal.throwIfAborted();
  const worker = new Worker(new URL("./🧵️meshopt-worker/🟦️.ts", import.meta.url), { type: "module" });
  try {
    for (const [index, item] of pending.entries()) {
      await pace(0.4 + 0.2 * (index / pending.length));
      const source = item.source.slice();
      const bytes = await new Promise<ArrayBuffer>((resolve, reject) => {
        const cleanup = () => { signal.removeEventListener("abort", abort); worker.onmessage = null; worker.onerror = null; };
        const abort = () => { cleanup(); reject(signal.reason); };
        worker.onmessage = event => { cleanup(); const value = event.data as { bytes?: ArrayBuffer; error?: string }; if (!(value.bytes instanceof ArrayBuffer) || value.bytes.byteLength !== item.size) reject(new Error(value.error ?? "mesh-parts.compressed")); else resolve(value.bytes); };
        worker.onerror = () => { cleanup(); reject(new Error("mesh-parts.compressed")); };
        signal.addEventListener("abort", abort, { once: true });
        if (signal.aborted) { abort(); return; }
        try { worker.postMessage({ source: source.buffer, count: item.compressed.count, stride: item.compressed.byteStride, mode: item.compressed.mode, filter: item.compressed.filter ?? "NONE" }, [source.buffer]); } catch (error) { cleanup(); reject(error); }
      }).catch(error => { signal.throwIfAborted(); throw new MeshPartFaultV1(item.part.name, error); });
      signal.throwIfAborted();
      item.view.buffer = item.model.buffers.push(new Uint8Array(bytes)) - 1;
      item.view.byteOffset = 0;
      const { EXT_meshopt_compression: _compressed, ...extensions } = item.view.extensions;
      if (Object.keys(extensions).length) item.view.extensions = extensions; else delete item.view.extensions;
    }
    for (const { document } of models) for (const key of ["extensionsUsed", "extensionsRequired"]) if (Array.isArray(document[key])) {
      document[key] = document[key].filter((name: string) => name !== "EXT_meshopt_compression");
      if (!document[key].length) delete document[key];
    }
  } finally { worker.terminate(); }
}

const roots = (document: Json): number[] => {
  const scene = document.scenes?.[document.scene ?? 0];
  if (scene) return scene.nodes ?? [];
  const children = new Set<number>((document.nodes ?? []).flatMap((node: Json) => node.children ?? []));
  return (document.nodes ?? []).map((_: Json, index: number) => index).filter((index: number) => !children.has(index));
};
//#endregion 🔖️Container

//#region 🔖️Merge
const posed = (part: MeshPartV1) => {
  const [x, y, z] = part.translation, [qx, qy, qz, qw] = part.rotation, [sx, sy, sz] = part.scale;
  return { translation: [x, z, -y] as Vector, rotation: [qx, qz, -qy, qw] as [number, number, number, number], scale: [sx, sz, sy] as Vector };
};

function shiftedTextures(value: unknown, by: number): unknown {
  if (Array.isArray(value)) return value.map((entry) => shiftedTextures(entry, by));
  if (typeof value !== "object" || value === null) return value;
  return Object.fromEntries(Object.entries(value).map(([key, entry]) => [
    key,
    key === "extras" ? entry : key.endsWith("Texture") && typeof (entry as Json)?.index === "number"
      ? { ...(shiftedTextures(entry, by) as Json), index: (entry as Json).index + by }
      : shiftedTextures(entry, by),
  ]));
}

function appendExtensionRows(target: Json, source: Json, name: string, table: string): number {
  const incoming = source.extensions?.[name]?.[table];
  if (!Array.isArray(incoming) || incoming.length === 0) return 0;
  const extensions = target.extensions ??= {};
  const extension = extensions[name] ??= {};
  const rows = extension[table] ??= [];
  const offset = rows.length;
  for (const row of incoming) rows.push(row);
  return offset;
}

/** 🧵️ Every part's document in one: nothing is re-encoded, so materials, textures and names survive. Each part hangs under one
 * node that carries its name and pose; skins, cameras and animations are left out. */
async function merged(parts: readonly MeshPartV1[], models: readonly Model[], pace: Pace): Promise<Model> {
  const out: Json = { asset: { version: "2.0" }, scene: 0, scenes: [{ nodes: [] as number[] }] };
  const tables = ["nodes", "meshes", "accessors", "bufferViews", "materials", "textures", "images", "samplers"] as const;
  for (const table of tables) out[table] = [];
  const used = new Set<string>(), required = new Set<string>(), buffers: Uint8Array[] = [];
  let size = 0;
  const breps: BrepAssemblyPart[] = [];
  for (const [index, { document, buffers: own }] of models.entries()) {
    let attachments: Awaited<ReturnType<typeof readBrepAttachments>>;
    try { attachments = await readBrepAttachments(document, own, () => pace(0.4 + 0.3 * (index / models.length))); } catch (error) { throw new MeshPartFaultV1(parts[index]!.name, error); }
    await pace(0.4 + 0.3 * (index / models.length));
    const base = Object.fromEntries(tables.map((table) => [table, out[table].length])) as Record<(typeof tables)[number], number>;
    const variantOffset = appendExtensionRows(out, document, "KHR_materials_variants", "variants");
    const lightOffset = appendExtensionRows(out, document, "KHR_lights_punctual", "lights");
    const starts = own.map((buffer) => {
      const padding = (4 - (size % 4)) % 4;
      if (padding > 0) buffers.push(new Uint8Array(padding)), (size += padding);
      const start = size;
      buffers.push(buffer), (size += buffer.length);
      return start;
    });
    const viewed = (view: Json): Json => ({ ...view, buffer: 0, byteOffset: starts[view.buffer ?? 0]! + (view.byteOffset ?? 0) });
    for (const view of document.bufferViews ?? []) {
      const moved = viewed(view), packed = view.extensions?.EXT_meshopt_compression;
      if (packed) moved.extensions = { ...view.extensions, EXT_meshopt_compression: viewed(packed) };
      out.bufferViews.push(moved);
    }
    for (const accessor of document.accessors ?? []) {
      const moved = { ...accessor };
      if (moved.bufferView !== undefined) moved.bufferView += base.bufferViews;
      if (moved.sparse) moved.sparse = { ...moved.sparse, indices: { ...moved.sparse.indices, bufferView: moved.sparse.indices.bufferView + base.bufferViews }, values: { ...moved.sparse.values, bufferView: moved.sparse.values.bufferView + base.bufferViews } };
      out.accessors.push(moved);
    }
    const attributes = (entries: Json): Json => Object.fromEntries(Object.entries(entries).map(([name, at]) => [name, (at as number) + base.accessors]));
    for (const mesh of document.meshes ?? []) {
      out.meshes.push({ ...mesh, primitives: mesh.primitives.map((primitive: Json) => {
        const moved: Json = { ...primitive, attributes: attributes(primitive.attributes) };
        if (moved.indices !== undefined) moved.indices += base.accessors;
        if (moved.material !== undefined) moved.material += base.materials;
        if (moved.targets) moved.targets = moved.targets.map(attributes);
        const draco = moved.extensions?.KHR_draco_mesh_compression;
        if (draco) moved.extensions = { ...moved.extensions, KHR_draco_mesh_compression: { ...draco, bufferView: draco.bufferView + base.bufferViews } };
        const variants = moved.extensions?.KHR_materials_variants;
        if (variants) {
          const mappings = variants.mappings.map((mapping: Json) => ({
            ...mapping, material: mapping.material + base.materials,
            variants: mapping.variants.map((variant: number) => variant + variantOffset),
          }));
          moved.extensions = { ...moved.extensions, KHR_materials_variants: { ...variants, mappings } };
        }
        return moved;
      }) });
    }
    out.materials.push(...((shiftedTextures(document.materials ?? [], base.textures) as Json[])));
    for (const texture of document.textures ?? []) {
      const moved = { ...texture };
      if (moved.source !== undefined) moved.source += base.images;
      if (moved.sampler !== undefined) moved.sampler += base.samplers;
      if (moved.extensions) moved.extensions = Object.fromEntries(Object.entries(moved.extensions).map(([name, entry]) => [name, (entry as Json).source === undefined ? entry : { ...(entry as Json), source: (entry as Json).source + base.images }]));
      out.textures.push(moved);
    }
    for (const image of document.images ?? []) out.images.push(image.bufferView === undefined ? image : { ...image, bufferView: image.bufferView + base.bufferViews });
    out.samplers.push(...(document.samplers ?? []));
    for (const { skin: _skin, camera: _camera, ...node } of document.nodes ?? []) {
      const moved: Json = { ...node };
      if (node.mesh !== undefined) moved.mesh += base.meshes;
      if (node.children) moved.children = node.children.map((child: number) => child + base.nodes);
      const instancing = node.extensions?.EXT_mesh_gpu_instancing;
      const light = node.extensions?.KHR_lights_punctual;
      if (instancing || light) {
        moved.extensions = { ...node.extensions };
        if (instancing) moved.extensions.EXT_mesh_gpu_instancing = { ...instancing, attributes: attributes(instancing.attributes) };
        if (light) moved.extensions.KHR_lights_punctual = { ...light, light: light.light + lightOffset };
      }
      out.nodes.push(moved);
    }
    const part = parts[index]!;
    const wrapper = out.nodes.length;
    const moved = (row: Omit<BrepAssemblyPart, "node">, node: number): BrepAssemblyPart => ({ node, ...(row.sourceBufferView === undefined ? {} : { sourceBufferView: row.sourceBufferView + base.bufferViews }), ...(row.topologyBufferView === undefined ? {} : { topologyBufferView: row.topologyBufferView + base.bufferViews }) });
    if (attachments.single) breps.push(moved(attachments.single, wrapper));
    for (const row of attachments.parts ?? []) breps.push(moved(row, row.node + base.nodes));
    if (breps.length > MAX_BREP_ASSEMBLY_PARTS) throw new MeshPartFaultV1(part.name, new Error("mesh-parts.brep-assembly"));
    out.scenes[0].nodes.push(out.nodes.length);
    out.nodes.push({ name: part.name, ...posed(part), children: roots(document).map((node) => node + base.nodes) });
    for (const name of document.extensionsUsed ?? []) {
      if (name === GLB_BREP_SOURCE_EXTENSION || name === GLB_BREP_TOPOLOGY_EXTENSION) used.add(BREP_ASSEMBLY_EXTENSION); else used.add(name);
    }
    for (const name of document.extensionsRequired ?? []) {
      if (name === GLB_BREP_SOURCE_EXTENSION || name === GLB_BREP_TOPOLOGY_EXTENSION) required.add(BREP_ASSEMBLY_EXTENSION); else required.add(name);
    }
  }
  if (breps.length) { (out.extensions ??= {})[BREP_ASSEMBLY_EXTENSION] = { parts: breps }; used.add(BREP_ASSEMBLY_EXTENSION); }
  for (const table of tables) if (out[table].length === 0) delete out[table];
  if (used.size > 0) out.extensionsUsed = [...used];
  if (required.size > 0) out.extensionsRequired = [...required];
  if (size > 0) out.buffers = [{ byteLength: size }];
  return { document: out, buffers };
}

async function gltfFile({ document, buffers }: Model, pace: Pace): Promise<Blob> {
  if (buffers.length === 0) return new Blob([JSON.stringify(document)], { type: MEDIA.gltf });
  const bytes = new Uint8Array(await new Blob(buffers as BlobPart[]).arrayBuffer());
  const encoded: string[] = [];
  const step = 3 * BATCH * 4;
  for (let from = 0; from < bytes.length; from += step) {
    await pace(0.7 + 0.3 * (from / bytes.length));
    encoded.push(btoa(String.fromCharCode(...bytes.subarray(from, from + step))));
  }
  const marker = "__buffer__";
  const [before, after] = JSON.stringify({ ...document, buffers: [{ byteLength: bytes.length, uri: marker }] }).split(marker) as [string, string];
  return new Blob([before, "data:application/octet-stream;base64,", ...encoded, after], { type: MEDIA.gltf });
}
//#endregion 🔖️Merge

//#region 🔖️Surfaces
const COMPONENTS: Readonly<Record<number, readonly [bytes: number, scale: number, read: (view: DataView, at: number) => number]>> = {
  5120: [1, 127, (view, at) => view.getInt8(at)], 5121: [1, 255, (view, at) => view.getUint8(at)],
  5122: [2, 32_767, (view, at) => view.getInt16(at, true)], 5123: [2, 65_535, (view, at) => view.getUint16(at, true)],
  5125: [4, 4_294_967_295, (view, at) => view.getUint32(at, true)], 5126: [4, 1, (view, at) => view.getFloat32(at, true)],
};

function values({ document, buffers }: Model, index: number, width: number): Float64Array {
  const accessor = document.accessors[index] as Json, [bytes, scale, read] = COMPONENTS[accessor.componentType]!;
  const out = new Float64Array(accessor.count * width);
  const span = (at: number) => {
    const view = document.bufferViews[at] as Json;
    if (view.extensions?.EXT_meshopt_compression) throw new Error("mesh-parts.compressed");
    const buffer = buffers[view.buffer ?? 0]!;
    return { data: new DataView(buffer.buffer, buffer.byteOffset + (view.byteOffset ?? 0), view.byteLength), stride: view.byteStride as number | undefined };
  };
  const factor = accessor.normalized ? 1 / scale : 1;
  if (accessor.bufferView !== undefined) {
    const { data, stride } = span(accessor.bufferView);
    for (let row = 0; row < accessor.count; row++) {
      const start = (accessor.byteOffset ?? 0) + row * (stride ?? width * bytes);
      for (let column = 0; column < width; column++) out[row * width + column] = read(data, start + column * bytes) * factor;
    }
  }
  if (accessor.sparse) {
    const { count, indices, values: replaced } = accessor.sparse as Json;
    const [size, , at] = COMPONENTS[indices.componentType]!;
    const rows = span(indices.bufferView).data, data = span(replaced.bufferView).data;
    for (let entry = 0; entry < count; entry++) {
      const row = at(rows, (indices.byteOffset ?? 0) + entry * size);
      for (let column = 0; column < width; column++) out[row * width + column] = read(data, (replaced.byteOffset ?? 0) + (entry * width + column) * bytes) * factor;
    }
  }
  return out;
}

type Matrix = readonly number[];
const IDENTITY: Matrix = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
const multiply = (a: Matrix, b: Matrix): Matrix => Array.from({ length: 16 }, (_, at) => [0, 1, 2, 3].reduce((sum, k) => sum + a[k * 4 + (at % 4)]! * b[Math.floor(at / 4) * 4 + k]!, 0));

function composed(node: Json): Matrix {
  if (node.matrix) return node.matrix;
  const [x, y, z, w] = node.rotation ?? [0, 0, 0, 1], [sx, sy, sz] = node.scale ?? [1, 1, 1], [tx, ty, tz] = node.translation ?? [0, 0, 0];
  return [
    (1 - 2 * (y * y + z * z)) * sx, 2 * (x * y + z * w) * sx, 2 * (x * z - y * w) * sx, 0,
    2 * (x * y - z * w) * sy, (1 - 2 * (x * x + z * z)) * sy, 2 * (y * z + x * w) * sy, 0,
    2 * (x * z + y * w) * sz, 2 * (y * z - x * w) * sz, (1 - 2 * (x * x + y * y)) * sz, 0,
    tx, ty, tz, 1,
  ];
}

/** 🩶️ The linear colour of a material's own appearance; `null` where the viewport's rule gives it the theme's neutral surface. */
function authoredColor(material: Json | undefined, vertexColors: boolean): Vector | null {
  if (material === undefined) return [1, 1, 1];
  const pbr = material.pbrMetallicRoughness ?? {};
  const [r, g, b, a] = pbr.baseColorFactor ?? [1, 1, 1, 1];
  const [er, eg, eb] = material.emissiveFactor ?? [0, 0, 0];
  const blended = material.alphaMode === "BLEND";
  const seen = {
    color: { r, g, b }, emissive: { r: er, g: eg, b: eb }, vertexColors,
    metalness: pbr.metallicFactor ?? 1, roughness: pbr.roughnessFactor ?? 1,
    transparent: blended, opacity: blended ? a : 1, alphaTest: material.alphaMode === "MASK" ? (material.alphaCutoff ?? 0.5) : 0,
    map: pbr.baseColorTexture, metalnessMap: pbr.metallicRoughnessTexture, roughnessMap: pbr.metallicRoughnessTexture,
    normalMap: material.normalTexture, aoMap: material.occlusionTexture, emissiveMap: material.emissiveTexture,
    transmission: material.extensions?.KHR_materials_transmission?.transmissionFactor ?? 0,
  };
  return worldGltfMaterialUnauthoredV1(seen as unknown as MeshStandardMaterial) ? null : [r, g, b];
}

/** 🔺️ The triangles of one part in the Y-up world. */
type SurfaceTexture = Readonly<{ texture: MeshSurfaceTextureV1; uv: Float64Array; vertexOffset: number }>;
type Surface = {
  name: string; positions: Float64Array; corners: Uint32Array; colors: (Vector | null)[]; tints: Uint16Array;
  textures?: ReadonlyMap<number, SurfaceTexture>;
  opacities?: ReadonlyMap<number, number>;
};
type SurfaceTextureReader = ReturnType<ReturnType<typeof meshSurfaceTexturesV1>>;

async function surface(part: MeshPartV1, source: Model, pace: Pace, share: number, readTexture?: SurfaceTextureReader): Promise<Surface> {
  const textures = readTexture ? new Map<number, SurfaceTexture>() : undefined;
  const opacities = readTexture ? new Map<number, number>() : undefined;
  const { document } = source;
  const positions: number[] = [], corners: number[] = [], tints: number[] = [], colors: (Vector | null)[] = [];
  const stack: [number, Matrix][] = roots(document).map((node) => [node, composed(posed(part))]);
  const seen = new Set<number>();
  while (stack.length > 0) {
    const [index, parent] = stack.pop()!;
    if (seen.has(index)) continue;
    seen.add(index);
    const node = document.nodes[index] as Json;
    const world = multiply(parent, composed(node));
    for (const child of node.children ?? []) stack.push([child, world]);
    if (node.mesh === undefined) continue;
    const [a, b, c] = [[world[0]!, world[1]!, world[2]!], [world[4]!, world[5]!, world[6]!], [world[8]!, world[9]!, world[10]!]];
    const mirrored = a![0]! * (b![1]! * c![2]! - b![2]! * c![1]!) - b![0]! * (a![1]! * c![2]! - a![2]! * c![1]!) + c![0]! * (a![1]! * b![2]! - a![2]! * b![1]!) < 0;
    for (const primitive of document.meshes[node.mesh].primitives as Json[]) {
      const mode = primitive.mode ?? 4;
      if (mode < 4 || primitive.attributes.POSITION === undefined) continue;
      if (primitive.extensions?.KHR_draco_mesh_compression) throw new Error("mesh-parts.compressed");
      const points = values(source, primitive.attributes.POSITION, 3);
      const indices = primitive.indices === undefined ? undefined : values(source, primitive.indices, 1);
      const base = positions.length / 3;
      for (let at = 0; at < points.length; at += 3) {
        const x = points[at]!, y = points[at + 1]!, z = points[at + 2]!;
        for (let row = 0; row < 3; row++) positions.push(world[row]! * x + world[4 + row]! * y + world[8 + row]! * z + world[12 + row]!);
        if (at % (BATCH * 3) === 0) await pace(share);
      }
      const material = document.materials?.[primitive.material];
      const tint = colors.push(authoredColor(material, primitive.attributes.COLOR_0 !== undefined)) - 1;
      const texture = readTexture && await readTexture(material);
      const alpha = material?.pbrMetallicRoughness?.baseColorFactor?.[3] ?? 1;
      if (opacities && material?.alphaMode === "BLEND") opacities.set(tint, Math.min(1, Math.max(0, alpha)));
      if (opacities && !texture && material?.alphaMode === "MASK" && alpha < (material.alphaCutoff ?? 0.5)) opacities.set(tint, 0);
      if (texture) {
        const channel = primitive.attributes["TEXCOORD_" + texture.channel];
        if (channel === undefined) throw new Error("mesh-parts.texture-coordinates");
        const uv = values(source, channel, 2);
        if (uv.length / 2 !== points.length / 3) throw new Error("mesh-parts.texture-coordinates");
        for (let at = 0; at < uv.length; at += 2) {
          const [u, v] = texture.coordinate(uv[at]!, uv[at + 1]!);
          uv[at] = u;
          uv[at + 1] = v;
          if (at % (BATCH * 2) === 0) await pace(share);
        }
        textures!.set(tint, { texture, uv, vertexOffset: base });
      }
      const count = indices?.length ?? points.length / 3;
      const vertex = (at: number) => {
        const found = indices ? indices[at]! : at;
        if (!(found < points.length / 3)) throw new Error("mesh-parts.index-out-of-range");
        return base + found;
      };
      for (let at = 0; at + 2 < count; at += mode === 4 ? 3 : 1) {
        const first = mode === 6 ? 0 : at;
        const second = mode === 5 && at % 2 === 1 ? at + 2 : at + 1, third = mode === 5 && at % 2 === 1 ? at + 1 : at + 2;
        corners.push(vertex(first), vertex(mirrored ? third : second), vertex(mirrored ? second : third));
        tints.push(tint);
        if (tints.length % BATCH === 0) await pace(share);
      }
    }
  }
  if (corners.length === 0) throw new Error("mesh-parts.no-triangles");
  return { name: part.name, positions: Float64Array.from(positions), corners: Uint32Array.from(corners), colors, tints: Uint16Array.from(tints), textures, opacities };
}

const zUp = (positions: Float64Array, at: number): Vector => [positions[at * 3]!, -positions[at * 3 + 2]!, positions[at * 3 + 1]!];
const faceNormal = ([ax, ay, az]: Vector, [bx, by, bz]: Vector, [cx, cy, cz]: Vector): Vector => {
  const u = [bx - ax, by - ay, bz - az], v = [cx - ax, cy - ay, cz - az];
  const n: Vector = [u[1]! * v[2]! - u[2]! * v[1]!, u[2]! * v[0]! - u[0]! * v[2]!, u[0]! * v[1]! - u[1]! * v[0]!];
  const length = Math.hypot(...n) || 1;
  return [n[0] / length, n[1] / length, n[2] / length];
};
const triangleCount = (surfaces: readonly Surface[]) => surfaces.reduce((sum, entry) => sum + entry.tints.length, 0);

async function objFile(surfaces: readonly Surface[], pace: Pace): Promise<Blob> {
  const chunks: string[] = [], total = triangleCount(surfaces), names = new Set<string>();
  let base = 1, done = 0, lines: string[] = [];
  const flush = async () => {
    chunks.push(lines.join("\n") + "\n"), (lines = []);
    await pace(0.6 + 0.4 * (done / total));
  };
  for (const entry of surfaces) {
    const stem = entry.name.replace(/\s+/gu, " ").trim() || "part";
    let name = stem;
    for (let number = 2; names.has(name); number++) name = `${stem} (${number})`;
    names.add(name);
    lines.push(`o ${name}`);
    for (let at = 0; at < entry.positions.length; at += 3) {
      lines.push(`v ${entry.positions[at]} ${entry.positions[at + 1]} ${entry.positions[at + 2]}`);
      if (lines.length >= BATCH) await flush();
    }
    for (let at = 0; at < entry.corners.length; at += 3, done++) {
      lines.push(`f ${base + entry.corners[at]!} ${base + entry.corners[at + 1]!} ${base + entry.corners[at + 2]!}`);
      if (lines.length >= BATCH) await flush();
    }
    base += entry.positions.length / 3;
  }
  await flush();
  return new Blob(chunks, { type: MEDIA.obj });
}

async function stlFile(surfaces: readonly Surface[], pace: Pace): Promise<Blob> {
  const total = triangleCount(surfaces), bytes = new Uint8Array(84 + total * 50), view = new DataView(bytes.buffer);
  view.setUint32(80, total, true);
  let at = 84, done = 0;
  for (const entry of surfaces) {
    for (let corner = 0; corner < entry.corners.length; corner += 3) {
      const points = [0, 1, 2].map((offset) => zUp(entry.positions, entry.corners[corner + offset]!).map((axis) => axis * STL_UNITS_PER_METRE) as Vector);
      for (const vector of [faceNormal(points[0]!, points[1]!, points[2]!), ...points]) for (const axis of vector) view.setFloat32(at, axis, true), (at += 4);
      at += 2;
      if (++done % BATCH === 0) await pace(0.6 + 0.4 * (done / total));
    }
  }
  return new Blob([bytes], { type: MEDIA.stl });
}

async function plyFile(surfaces: readonly Surface[], pace: Pace): Promise<Blob> {
  const total = triangleCount(surfaces), vertices = surfaces.reduce((sum, entry) => sum + entry.positions.length / 3, 0);
  const header = new TextEncoder().encode(`ply\nformat binary_little_endian 1.0\nelement vertex ${vertices}\nproperty float x\nproperty float y\nproperty float z\nelement face ${total}\nproperty list uchar uint vertex_indices\nend_header\n`);
  const points = new DataView(new ArrayBuffer(vertices * 12)), faces = new DataView(new ArrayBuffer(total * 13));
  let base = 0, point = 0, face = 0;
  for (const entry of surfaces) {
    for (let at = 0; at < entry.positions.length / 3; at++) {
      for (const axis of zUp(entry.positions, at)) points.setFloat32(point, axis, true), (point += 4);
      if (at % BATCH === 0) await pace(0.6);
    }
    for (let at = 0; at < entry.corners.length; at += 3) {
      faces.setUint8(face++, 3);
      for (let offset = 0; offset < 3; offset++) faces.setUint32(face, base + entry.corners[at + offset]!, true), (face += 4);
      if (at % (BATCH * 3) === 0) await pace(0.8);
    }
    base += entry.positions.length / 3;
  }
  return new Blob([header, points, faces], { type: MEDIA.ply });
}

const WIDTH = 2_048;
const HEIGHT = 1_536;
const SAMPLES = 2;
/** 📷️ Towards the camera from the target: the isometric start view. */
const VIEW: Vector = [4, -4, 3];

function pngChunk(kind: string, data: Uint8Array): Uint8Array<ArrayBuffer> {
  const chunk = new Uint8Array(12 + data.length), view = new DataView(chunk.buffer);
  view.setUint32(0, data.length);
  for (let at = 0; at < 4; at++) chunk[4 + at] = kind.charCodeAt(at);
  chunk.set(data, 8);
  view.setUint32(8 + data.length, crc32(chunk.subarray(4, 8 + data.length)));
  return chunk;
}

const dot = (a: Vector, b: Vector): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const normalized = ([x, y, z]: Vector): Vector => {
  const length = Math.hypot(x, y, z) || 1;
  return [x / length, y / length, z / length];
};
const linear = (hex: string): Vector => {
  const color = new Color(hex);
  return [color.r, color.g, color.b];
};
const encoded = (channel: number): number => {
  const value = Math.min(1, Math.max(0, channel));
  return Math.round(255 * (value <= 0.0031308 ? value * 12.92 : 1.055 * value ** (1 / 2.4) - 0.055));
};

/** 💡️ The share of its colour a matte face turned `normal` shows under the viewport's default light rig. */
function lighting(): (normal: Vector) => Vector {
  const rig = world3dLightRigV1(null);
  const ambient = linear(rig.ambient.color), sky = linear(rig.hemisphere.sky), ground = linear(rig.hemisphere.ground);
  const directional = [...(rig.key ? [rig.key] : []), ...rig.fills].map((light) => ({ direction: normalized(light.direction), color: linear(light.color), intensity: light.intensity }));
  return (normal) => {
    const up = 0.5 * normal[2] + 0.5;
    return [0, 1, 2].map((channel) =>
      (ambient[channel]! * rig.ambient.intensity + (ground[channel]! + (sky[channel]! - ground[channel]!) * up) * rig.hemisphere.intensity +
        directional.reduce((sum, light) => sum + light.color[channel]! * light.intensity * Math.max(0, dot(normal, light.direction)), 0)) / Math.PI) as Vector;
  };
}

function featureEdges(entry: Surface): Float32Array | null {
  const crease = glbOutlineCreaseDegreesV1(entry.tints.length);
  if (crease === null) return null;
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(Float32Array.from(entry.positions), 3));
  const corners = entry.opacities?.size
    ? entry.corners.filter((_, offset) => !entry.opacities!.has(entry.tints[Math.floor(offset / 3)]!))
    : entry.corners;
  geometry.setIndex(new BufferAttribute(corners, 1));
  const edges = new EdgesGeometry(geometry, crease);
  const points = Float32Array.from(edges.getAttribute("position").array);
  edges.dispose(), geometry.dispose();
  return points;
}

type RasterFace = Readonly<{ entry: Surface; corner: number; opacity?: number }>;
type TransparentFace = RasterFace & Readonly<{ distance: number }>;

function* opaqueFaces(surfaces: readonly Surface[]): Generator<RasterFace> {
  for (const entry of surfaces) {
    if (entry.opacities?.size === entry.colors.length) continue;
    for (let corner = 0; corner < entry.corners.length; corner += 3) {
      if (!entry.opacities?.has(entry.tints[corner / 3]!)) yield { entry, corner };
    }
  }
}

async function transparentFaces(surfaces: readonly Surface[], toward: Vector, pace: Pace): Promise<readonly TransparentFace[]> {
  let faces: TransparentFace[] = [], scanned = 0;
  for (const entry of surfaces) {
    if (!entry.opacities?.size) continue;
    for (let corner = 0; corner < entry.corners.length; corner += 3) {
      const opacity = entry.opacities.get(entry.tints[corner / 3]!) ?? 0;
      if (opacity > 0) {
        const distance = (dot(toward, zUp(entry.positions, entry.corners[corner]!))
          + dot(toward, zUp(entry.positions, entry.corners[corner + 1]!))
          + dot(toward, zUp(entry.positions, entry.corners[corner + 2]!))) / 3;
        faces.push({ entry, corner, opacity, distance });
      }
      if (++scanned % BATCH === 0) await pace(0.6);
    }
  }
  for (let from = 0; from < faces.length; from += BATCH) {
    const run = faces.slice(from, from + BATCH).sort((a, b) => a.distance - b.distance);
    for (let at = 0; at < run.length; at++) faces[from + at] = run[at]!;
    await pace(0.6);
  }
  if (faces.length <= BATCH) return faces;
  let merged = new Array<TransparentFace>(faces.length);
  for (let span = BATCH; span < faces.length; span *= 2) {
    for (let from = 0; from < faces.length; from += 2 * span) {
      const middle = Math.min(from + span, faces.length), end = Math.min(from + 2 * span, faces.length);
      let left = from, right = middle;
      for (let at = from; at < end; at++) {
        const takeLeft = right === end || (left < middle && faces[left]!.distance <= faces[right]!.distance);
        merged[at] = faces[takeLeft ? left++ : right++]!;
        if (at % BATCH === 0) await pace(0.6);
      }
    }
    [faces, merged] = [merged, faces];
  }
  return faces;
}

const linearByte = Float64Array.from({ length: 256 }, (_, byte) => {
  const value = byte / 255;
  return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
});

function compositeSample(samples: Uint8Array, at: number, red: number, green: number, blue: number, opacity: number): void {
  if (opacity === 0) return;
  const background = samples[at + 3]! * (1 - opacity) / 255;
  const alpha = opacity + background;
  const foregroundShare = opacity / alpha, backgroundShare = background / alpha;
  samples[at] = encoded(linearByte[red]! * foregroundShare + linearByte[samples[at]!]! * backgroundShare);
  samples[at + 1] = encoded(linearByte[green]! * foregroundShare + linearByte[samples[at + 1]!]! * backgroundShare);
  samples[at + 2] = encoded(linearByte[blue]! * foregroundShare + linearByte[samples[at + 2]!]! * backgroundShare);
  samples[at + 3] = Math.round(255 * alpha);
}

const sharedEdgeIncluded = (a: Vector, b: Vector, area: number): boolean =>
  area > 0 ? a[1] < b[1] || (a[1] === b[1] && a[0] > b[0]) : b[1] < a[1] || (b[1] === a[1] && b[0] > a[0]);

/** 🖼️ The surfaces as the viewport shows them from its start view: theme or authored colour under its light rig, its feature
 * outlines, supersampled, on a transparent ground. */
async function pngFile(surfaces: readonly Surface[], paint: MeshPaintV1, pace: Pace): Promise<Blob> {
  const toward = normalized(VIEW);
  const right = normalized([-toward[1], toward[0], 0]);
  const up: Vector = [toward[1] * right[2] - toward[2] * right[1], toward[2] * right[0] - toward[0] * right[2], toward[0] * right[1] - toward[1] * right[0]];
  const low = [Infinity, Infinity, Infinity], high = [-Infinity, -Infinity, -Infinity];
  const seen = (point: Vector): Vector => [dot(point, right), dot(point, up), dot(point, toward)];
  for (const entry of surfaces) {
    for (let at = 0; at < entry.positions.length / 3; at++) {
      const point = seen(zUp(entry.positions, at));
      for (let axis = 0; axis < 3; axis++) (low[axis] = Math.min(low[axis]!, point[axis]!)), (high[axis] = Math.max(high[axis]!, point[axis]!));
      if (at % BATCH === 0) await pace(0.6);
    }
  }
  const width = WIDTH * SAMPLES, height = HEIGHT * SAMPLES;
  const scale = 0.92 * Math.min(width / (high[0]! - low[0]! || 1), height / (high[1]! - low[1]! || 1));
  const screen = ([x, y, z]: Vector): Vector => [width / 2 + (x - (low[0]! + high[0]!) / 2) * scale, height / 2 - (y - (low[1]! + high[1]!) / 2) * scale, z];
  const samples = new Uint8Array(width * height * 4), depth = new Float32Array(width * height).fill(-Infinity);
  const lit = lighting(), neutral = linear(paint.surface), total = triangleCount(surfaces);
  const texel = new Float32Array(4), transparent = await transparentFaces(surfaces, toward, pace);
  const raster = async (faces: Iterable<RasterFace>, progressFrom: number, progressSpan: number, count: number) => {
    let painted = 0;
    for (const { entry, corner, opacity } of faces) {
      const world = [0, 1, 2].map((offset) => zUp(entry.positions, entry.corners[corner + offset]!)) as [Vector, Vector, Vector];
      const [a, b, c] = world.map((point) => screen(seen(point))) as [Vector, Vector, Vector];
      const area = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
      const share = progressFrom + progressSpan * (painted++ / count);
      if (painted % 256 === 0) await pace(share);
      if (area === 0) continue;
      const face = faceNormal(...world);
      const light = lit(dot(face, toward) < 0 ? [-face[0], -face[1], -face[2]] : face);
      const tint = entry.tints[corner / 3]!;
      const base = entry.colors[tint] ?? neutral;
      const gainR = base[0] * light[0], gainG = base[1] * light[1], gainB = base[2] * light[2];
      const red = encoded(gainR), green = encoded(gainG), blue = encoded(gainB);
      const textured = entry.textures?.get(tint);
      let au = 0, av = 0, bu = 0, bv = 0, cu = 0, cv = 0;
      if (textured) {
        const uvIndex = (index: number) => 2 * (entry.corners[corner + index]! - textured.vertexOffset);
        const first = uvIndex(0), second = uvIndex(1), third = uvIndex(2);
        au = textured.uv[first]!; av = textured.uv[first + 1]!;
        bu = textured.uv[second]!; bv = textured.uv[second + 1]!;
        cu = textured.uv[third]!; cv = textured.uv[third + 1]!;
      }
      const includeU = opacity === undefined || sharedEdgeIncluded(b, c, area);
      const includeV = opacity === undefined || sharedEdgeIncluded(c, a, area);
      const includeW = opacity === undefined || sharedEdgeIncluded(a, b, area);
      const left = Math.max(0, Math.floor(Math.min(a[0], b[0], c[0]))), right = Math.min(width - 1, Math.ceil(Math.max(a[0], b[0], c[0])));
      const top = Math.max(0, Math.floor(Math.min(a[1], b[1], c[1]))), bottom = Math.min(height - 1, Math.ceil(Math.max(a[1], b[1], c[1])));
      if (left > right || top > bottom) continue;
      const sliceRows = Math.max(1, Math.floor((BATCH * 8) / (right - left + 1)));
      let nextSlice = top + sliceRows - 1;
      for (let y = top; y <= bottom; y++) {
        for (let x = left; x <= right; x++) {
          const u = ((b[0] - x) * (c[1] - y) - (c[0] - x) * (b[1] - y)) / area, v = ((c[0] - x) * (a[1] - y) - (a[0] - x) * (c[1] - y)) / area;
          const w = opacity === undefined ? 1 - u - v : ((a[0] - x) * (b[1] - y) - (b[0] - x) * (a[1] - y)) / area;
          if (u < 0 || v < 0 || w < 0 || (u === 0 && !includeU) || (v === 0 && !includeV) || (w === 0 && !includeW)) continue;
          const z = u * a[2] + v * b[2] + w * c[2];
          const at = y * width + x;
          if (z <= depth[at]!) continue;
          let r = red, g = green, bl = blue;
          if (textured) {
            if (!textured.texture.sample(u * au + v * bu + w * cu, u * av + v * bv + w * cv, texel)) continue;
            r = encoded(gainR * texel[0]!);
            g = encoded(gainG * texel[1]!);
            bl = encoded(gainB * texel[2]!);
          }
          const pixel = at * 4;
          if (opacity !== undefined) {
            compositeSample(samples, pixel, r, g, bl, textured ? opacity * texel[3]! : opacity);
          } else {
            samples[pixel] = r;
            samples[pixel + 1] = g;
            samples[pixel + 2] = bl;
            samples[pixel + 3] = 255;
            depth[at] = z;
          }
        }
        if (y === nextSlice) {
          nextSlice += sliceRows;
          const scanned = (y - top + 1) / (bottom - top + 1);
          await pace(progressFrom + progressSpan * ((painted - 1 + scanned) / count));
        }
      }
    }
  };
  const edgeShare = transparent.length > 0 ? 0.76 : 0.85;
  await raster(opaqueFaces(surfaces), 0.6, edgeShare - 0.6, total - transparent.length);
  const line = new Color(paint.edge).getHexString(), ink = [0, 2, 4].map((at) => Number.parseInt(line.slice(at, at + 2), 16));
  const lift = 0.004 * (high[2]! - low[2]! || 1);
  for (const entry of surfaces) {
    await pace(edgeShare);
    const points = featureEdges(entry);
    if (points === null) continue;
    const end = (at: number): Vector => screen(seen([points[at]!, -points[at + 2]!, points[at + 1]!]));
    for (let at = 0; at < points.length; at += 6) {
      const from = end(at), to = end(at + 3);
      const steps = Math.max(1, Math.ceil(Math.max(Math.abs(to[0] - from[0]), Math.abs(to[1] - from[1]))));
      for (let step = 0; step <= steps; step++) {
        const share = step / steps;
        const x = Math.round(from[0] + (to[0] - from[0]) * share), y = Math.round(from[1] + (to[1] - from[1]) * share), z = from[2] + (to[2] - from[2]) * share;
        for (let dy = 0; dy < SAMPLES; dy++) {
          for (let dx = 0; dx < SAMPLES; dx++) {
            const column = x + dx, row = y + dy, pixel = row * width + column;
            if (column < 0 || row < 0 || column >= width || row >= height || z + lift < depth[pixel]!) continue;
            samples[pixel * 4] = ink[0]!, samples[pixel * 4 + 1] = ink[1]!, samples[pixel * 4 + 2] = ink[2]!, samples[pixel * 4 + 3] = 255;
            if (transparent.length > 0) depth[pixel] = Math.max(depth[pixel]!, z);
          }
        }
      }
      if (at % (BATCH * 6) === 0) await pace(edgeShare + 0.02);
    }
  }
  if (transparent.length > 0) await raster(transparent, 0.78, 0.11, transparent.length);
  const pixels = new Uint8Array((WIDTH * 4 + 1) * HEIGHT);
  for (let y = 0; y < HEIGHT; y++) {
    for (let x = 0; x < WIDTH; x++) {
      let red = 0, green = 0, blue = 0, covered = 0;
      for (let dy = 0; dy < SAMPLES; dy++) {
        for (let dx = 0; dx < SAMPLES; dx++) {
          const at = ((y * SAMPLES + dy) * width + x * SAMPLES + dx) * 4;
          const alpha = samples[at + 3]!;
          if (alpha === 0) continue;
          red += samples[at]! * alpha, green += samples[at + 1]! * alpha, blue += samples[at + 2]! * alpha, covered += alpha;
        }
      }
      if (covered === 0) continue;
      const to = y * (WIDTH * 4 + 1) + 1 + x * 4;
      pixels[to] = Math.round(red / covered), pixels[to + 1] = Math.round(green / covered), pixels[to + 2] = Math.round(blue / covered), pixels[to + 3] = Math.round(covered / (SAMPLES * SAMPLES));
    }
    if (y % 64 === 0) await pace(0.9 + 0.1 * (y / HEIGHT));
  }
  const head = new Uint8Array(13), view = new DataView(head.buffer);
  view.setUint32(0, WIDTH), view.setUint32(4, HEIGHT);
  head.set([8, 6, 0, 0, 0], 8);
  const data = new Uint8Array(await new Response(new Blob([pixels]).stream().pipeThrough(new CompressionStream("deflate"))).arrayBuffer());
  return new Blob([new Uint8Array([137, 80, 78, 71, 13, 10, 26, 10]), pngChunk("IHDR", head), pngChunk("IDAT", data), pngChunk("IEND", new Uint8Array(0))], { type: MEDIA.png });
}
//#endregion 🔖️Surfaces

/** 📤️ The one file of the parts list. A single unposed GLB asked for as GLB is handed over byte for byte. */
export async function writeMeshPartsV1({ format, parts }: MeshPartsV1, { read, signal, progress, paint, readTexturePixels }: MeshPartsSourceV1): Promise<Blob> {
  if (format === "png" && paint === undefined) throw new Error("mesh-parts.paint-missing");
  const pace = pacing({ signal, progress });
  const sources: Uint8Array[] = [];
  const models: Model[] = [];
  const readable = async <Result,>(part: MeshPartV1, run: () => Result | Promise<Result>): Promise<Result> => {
    try {
      return await run();
    } catch (error) {
      signal.throwIfAborted();
      throw new MeshPartFaultV1(part.name, error);
    }
  };
  const unposed = (part: MeshPartV1) => part.translation.every((axis) => axis === 0) && part.rotation.join() === "0,0,0,1" && part.scale.every((axis) => axis === 1);
  for (const [index, part] of parts.entries()) {
    await pace(0.4 * (index / parts.length));
    const bytes = await readable(part, () => (part.url.startsWith("data:") ? decoded(part.url) : read(part.url, signal)));
    signal.throwIfAborted();
    sources.push(bytes);
    const exact = format === "glb" && parts.length === 1 && unposed(part) && isGlb(bytes);
    models.push(await readable(part, async () => {
      const parsed = model(bytes, isGlb(bytes));
      const compressed = (parsed.document.bufferViews ?? []).some((view: Json) => view.extensions?.EXT_meshopt_compression);
      if (exact || compressed) {
        if (!isGlb(bytes) || !hasGlbFraming(bytes)) throw new Error("mesh-parts.damaged-glb");
        const steps = modelGlbStepsV1(part.name, "model/gltf-binary", bytes as Uint8Array<ArrayBuffer>, exact ? Number.MAX_SAFE_INTEGER : MAXIMUM_MESHOPT_DECODED_BYTES);
        for (let step = steps.next(); !step.done; step = steps.next()) await pace(0.4 * step.value);
        signal.throwIfAborted();
      }
      return parsed;
    }));
  }
  let file: Blob;
  if (format === "glb" && parts.length === 1 && unposed(parts[0]!) && isGlb(sources[0]!)) {
    file = new Blob([sources[0] as BlobPart], { type: MEDIA.glb });
  } else if (format === "glb" || format === "gltf") {
    await normalizeMeshopt(models, parts, signal, pace);
    const one = await merged(parts, models, pace);
    file = format === "glb" ? writeGlbBlob(one.document, one.buffers as BlobPart[]) : await gltfFile(one, pace);
  } else {
    await normalizeMeshopt(models, parts, signal, pace);
    const surfaces: Surface[] = [];
    const textures = format === "png" ? meshSurfaceTexturesV1(signal, readTexturePixels) : undefined;
    for (const [index, part] of parts.entries()) {
      const model = models[index]!;
      surfaces.push(await readable(part, () => surface(part, model, pace, 0.4 + 0.2 * (index / parts.length), textures?.(model))));
    }
    file = format === "png" ? await pngFile(surfaces, paint!, pace) : await { obj: objFile, stl: stlFile, ply: plyFile }[format](surfaces, pace);
  }
  signal.throwIfAborted();
  progress(1_000, 1_000);
  return file;
}
