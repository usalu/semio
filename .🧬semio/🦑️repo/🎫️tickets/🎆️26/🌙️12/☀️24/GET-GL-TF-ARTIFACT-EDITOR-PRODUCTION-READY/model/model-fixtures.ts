#!/usr/bin/env repo
/** 🧫️ Writes the scene-assembly fixtures. Expected values come from third parties only: meshoptimizer encodes and decodes the
 * meshopt cases, three.js GLTFLoader reads the assembly document. */
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { MeshoptEncoder, MeshoptDecoder } from "meshoptimizer";
import * as THREE from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";

const out = join(process.cwd(), "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/🧪️tests/🧫️fixtures");
mkdirSync(out, { recursive: true });
const base64 = (bytes: ArrayBufferView) => Buffer.from(bytes.buffer, bytes.byteOffset, bytes.byteLength).toString("base64");

let state = 7;
const random = () => ((state = (Math.imul(state, 48271) >>> 0) % 2147483647) / 2147483647);

await Promise.all([MeshoptEncoder.ready, MeshoptDecoder.ready]);
const cases: unknown[] = [];
const push = (name: string, source: Uint8Array, count: number, stride: number, mode: string, filter = "NONE") => {
  const encoded = MeshoptEncoder.encodeGltfBuffer(source, count, stride, mode);
  const decoded = new Uint8Array(count * stride);
  MeshoptDecoder.decodeGltfBuffer(decoded, count, stride, encoded, mode, filter);
  cases.push({ name, mode, filter, count, stride, encoded: base64(encoded), decoded: base64(decoded) });
};
for (const [count, stride] of [[1, 4], [17, 8], [300, 12], [700, 32]] as const) {
  const source = new Uint8Array(count * stride);
  for (let at = 0; at < source.length; at++) source[at] = at % stride < stride / 2 ? Math.floor(at / stride / 3) & 255 : Math.floor(random() * 256);
  push(`attributes-${count}x${stride}`, source, count, stride, "ATTRIBUTES");
}
const grid: number[] = [];
for (let y = 0; y < 20; y++) for (let x = 0; x < 20; x++) { const a = y * 21 + x; grid.push(a, a + 1, a + 21, a + 21, a + 1, a + 22); }
const shuffled = [...grid, 4, 900, 17, 3000, 2, 70000, 0, 1, 2];
for (const [name, list, stride] of [["grid-2", grid, 2], ["grid-4", grid, 4], ["jumps-4", shuffled, 4]] as const) {
  const source = stride === 2 ? new Uint8Array(new Uint16Array(list).buffer) : new Uint8Array(new Uint32Array(list).buffer);
  push(`triangles-${name}`, source, list.length, stride, "TRIANGLES");
  push(`indices-${name}`, source, list.length, stride, "INDICES");
}
const unit = (size: number, count: number) => {
  const values = new Float32Array(count * 4);
  for (let element = 0; element < count; element++) {
    const vector = Array.from({ length: size }, () => random() * 2 - 1);
    const length = Math.hypot(...vector) || 1;
    vector.forEach((value, at) => (values[element * 4 + at] = value / length));
    if (size === 3) values[element * 4 + 3] = element % 2 ? 1 : -1;
  }
  return values;
};
push("filter-octahedral-4", MeshoptEncoder.encodeFilterOct(unit(3, 33), 33, 4, 8), 33, 4, "ATTRIBUTES", "OCTAHEDRAL");
push("filter-octahedral-8", MeshoptEncoder.encodeFilterOct(unit(3, 33), 33, 8, 12), 33, 8, "ATTRIBUTES", "OCTAHEDRAL");
push("filter-quaternion", MeshoptEncoder.encodeFilterQuat(unit(4, 41), 41, 8, 12), 41, 8, "ATTRIBUTES", "QUATERNION");
push("filter-exponential", MeshoptEncoder.encodeFilterExp(Float32Array.from({ length: 60 }, () => random() * 2000 - 1000), 20, 12, 15), 20, 12, "ATTRIBUTES", "EXPONENTIAL");
// @ts-expect-error meshoptimizer ships its scalar reference decoder without types
const { MeshoptDecoder: reference } = await import("meshoptimizer/meshopt_decoder_reference.js");
const words = Int32Array.from([-128, -127, -126, -1, 0, 1, 100, 127].flatMap((exponent) => [1, -3, 0x7fffff].map((mantissa) => (exponent << 24) | (mantissa & 0xffffff))));
const extreme = MeshoptEncoder.encodeVertexBuffer(new Uint8Array(words.buffer), words.length, 4);
const scalar = new Uint8Array(words.length * 4);
reference.decodeGltfBuffer(scalar, words.length, 4, extreme, "ATTRIBUTES", "EXPONENTIAL");
cases.push({ name: "filter-exponential-extremes", mode: "ATTRIBUTES", filter: "EXPONENTIAL", count: words.length, stride: 4, encoded: base64(extreme), decoded: base64(scalar) });
const fast = new Uint8Array(words.length * 4);
MeshoptDecoder.decodeGltfBuffer(fast, words.length, 4, extreme, "ATTRIBUTES", "EXPONENTIAL");
console.log("wasm decoder equals the scalar reference on extreme exponents:", Buffer.from(fast).equals(Buffer.from(scalar)));
writeFileSync(join(out, "meshopt.json"), JSON.stringify({ cases }, null, 1) + "\n");

const chunks: Uint8Array[] = [];
const bufferViews: Record<string, unknown>[] = [];
const accessors: Record<string, unknown>[] = [];
let offset = 0;
const view = (data: ArrayBufferView, stride?: number) => {
  const bytes = new Uint8Array(data.buffer, data.byteOffset, data.byteLength);
  const padded = new Uint8Array((bytes.length + 3) & ~3);
  padded.set(bytes);
  bufferViews.push({ buffer: 0, byteOffset: offset, byteLength: bytes.length, ...(stride ? { byteStride: stride } : {}) });
  chunks.push(padded);
  offset += padded.length;
  return bufferViews.length - 1;
};
const widths: Record<string, number> = { SCALAR: 1, VEC2: 2, VEC3: 3, VEC4: 4, MAT4: 16 };
const codes = new Map<unknown, number>([[Float32Array, 5126], [Uint8Array, 5121], [Uint16Array, 5123], [Int16Array, 5122]]);
const accessor = (data: Float32Array | Uint8Array | Uint16Array | Int16Array, type: string, extra: Record<string, unknown> = {}, padded = widths[type]!) => {
  const count = data.length / padded;
  const stride = padded !== widths[type] ? padded * data.BYTES_PER_ELEMENT : undefined;
  const bounds: Record<string, number[]> = {};
  if (type === "VEC3" || type === "SCALAR") {
    for (const [key, pick] of [["min", Math.min], ["max", Math.max]] as const) bounds[key] = Array.from({ length: widths[type]! }, (_, axis) => pick(...Array.from({ length: count }, (_, at) => data[at * padded + axis]!)));
  }
  accessors.push({ bufferView: view(data, stride), componentType: codes.get(data.constructor), count, type, ...bounds, ...extra });
  return accessors.length - 1;
};
const f = (...values: number[]) => new Float32Array(values);

const quad = accessor(f(0, 0, 0, 2, 0, 0, 2, 1, 0, 0, 1, 0), "VEC3");
const normals = accessor(f(0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1), "VEC3");
const uv0 = accessor(f(0, 0, 1, 0, 1, 1, 0, 1), "VEC2");
const uv1 = accessor(new Uint16Array([0, 0, 65535, 0, 65535, 65535, 0, 65535]), "VEC2", { normalized: true });
const colors = accessor(new Uint8Array([255, 0, 0, 0, 0, 255, 0, 0, 0, 0, 255, 0, 255, 255, 255, 0]), "VEC3", { normalized: true }, 4);
const quadIndices = accessor(new Uint16Array([0, 1, 2, 0, 2, 3]), "SCALAR");
const strip = accessor(f(0, 0, 0, 1, 0, 0, 0, 1, 0, 1, 1, 0, 0, 2, 0), "VEC3");
const fanIndices = accessor(new Uint8Array([0, 1, 2, 3]), "SCALAR");
const quantized = accessor(new Int16Array([0, 0, 0, 0, 32767, 0, 0, 0, 0, 16384, -32767, 0]), "VEC3", { normalized: true }, 4);
const lines = accessor(f(0, 0, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0), "VEC3");
const joints = accessor(new Uint8Array([0, 1, 0, 0, 0, 1, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0]), "VEC4");
const weights = accessor(f(1, 0, 0, 0, 0.5, 0.5, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0), "VEC4");
const identity = accessor(f(1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1), "MAT4");
const sparseIndices = view(new Uint16Array([2]));
const sparseValues = view(f(0, 0, 3));
accessors.push({ componentType: 5126, count: 4, type: "VEC3", min: [0, 0, 0], max: [0, 0, 3], sparse: { count: 1, indices: { bufferView: sparseIndices, componentType: 5123 }, values: { bufferView: sparseValues } } });
const morph = accessors.length - 1;
const times = accessor(f(0, 0.5, 1.5), "SCALAR");
const translations = accessor(f(0, 0, 0, 0, 1, 0, 0, 0, 0), "VEC3");
const spline = accessor(f(...Array.from({ length: 36 }, (_, at) => (at % 12 === 7 ? 1 : 0))), "VEC4");

const png = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhWpEbwAAAABJRU5ErkJggg==";
const data = new Uint8Array(offset);
chunks.reduce((at, chunk) => (data.set(chunk, at), at + chunk.length), 0);
const document: any = {
  asset: { version: "2.0" },
  extensionsUsed: ["KHR_lights_punctual", "KHR_mesh_quantization", "KHR_texture_transform", "KHR_materials_clearcoat", "KHR_materials_ior", "KHR_materials_transmission", "KHR_materials_volume", "KHR_materials_emissive_strength", "KHR_materials_specular", "KHR_materials_sheen", "KHR_materials_iridescence", "KHR_materials_anisotropy", "KHR_materials_dispersion", "KHR_materials_unlit"],
  extensionsRequired: ["KHR_mesh_quantization"],
  extensions: { KHR_lights_punctual: { lights: [{ type: "point", color: [1, 0.5, 0.25], intensity: 3, range: 7 }, { type: "spot", intensity: 2, spot: { innerConeAngle: 0.1, outerConeAngle: 0.4 } }] } },
  scene: 0,
  scenes: [{ nodes: [0, 4] }],
  nodes: [
    { name: "root", translation: [1, 2, 3], rotation: [0, 0.7071067811865476, 0, 0.7071067811865476], scale: [2, 2, 2], children: [1, 2, 3] },
    { name: "matrix", mesh: 0, matrix: [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 5, 0, 0, 1] },
    { name: "shapes", mesh: 1, translation: [0, -2, 0] },
    { name: "lamp", extensions: { KHR_lights_punctual: { light: 0 } }, camera: 0, children: [] as number[] },
    { name: "rig", children: [5, 6] },
    { name: "skinned", mesh: 2, skin: 0, extensions: { KHR_lights_punctual: { light: 1 } } },
    { name: "bone", translation: [0, 1, 0], camera: 1, children: [] as number[] },
  ],
  cameras: [{ name: "Front", type: "perspective", perspective: { yfov: 0.6, aspectRatio: 1.5, znear: 0.2, zfar: 50 } }, { type: "orthographic", orthographic: { xmag: 2, ymag: 3, znear: 0, zfar: 10 } }],
  meshes: [
    { name: "quad", weights: [0.25], primitives: [{ attributes: { POSITION: quad, NORMAL: normals, TEXCOORD_0: uv0, TEXCOORD_1: uv1, COLOR_0: colors }, indices: quadIndices, material: 0, targets: [{ POSITION: morph }] }] },
    { name: "shapes", primitives: [{ attributes: { POSITION: strip }, mode: 5, material: 1 }, { attributes: { POSITION: quad }, indices: fanIndices, mode: 6 }, { attributes: { POSITION: quantized } }, { attributes: { POSITION: lines }, mode: 1 }, { attributes: { POSITION: lines }, mode: 2 }, { attributes: { POSITION: lines }, mode: 0 }] },
    { name: "skinned", primitives: [{ attributes: { POSITION: quad, JOINTS_0: joints, WEIGHTS_0: weights }, indices: quadIndices }] },
  ],
  skins: [{ joints: [4, 6], inverseBindMatrices: identity }],
  animations: [{ name: "Walk", samplers: [{ input: times, output: translations }, { input: times, output: spline, interpolation: "CUBICSPLINE" }], channels: [{ sampler: 0, target: { node: 6, path: "translation" } }, { sampler: 1, target: { node: 4, path: "rotation" } }] }],
  materials: [
    { name: "full", pbrMetallicRoughness: { baseColorFactor: [0.5, 0.25, 0.125, 1], metallicFactor: 0.3, roughnessFactor: 0.7, baseColorTexture: { index: 0, extensions: { KHR_texture_transform: { offset: [0.1, 0.2], rotation: 0.3, scale: [2, 3], texCoord: 1 } } } }, normalTexture: { index: 0, scale: 0.8 }, occlusionTexture: { index: 0, texCoord: 1, strength: 0.6 }, emissiveFactor: [0.1, 0.2, 0.3], alphaMode: "MASK", alphaCutoff: 0.4, doubleSided: true,
      extensions: { KHR_materials_clearcoat: { clearcoatFactor: 0.9, clearcoatRoughnessFactor: 0.15 }, KHR_materials_ior: { ior: 1.33 }, KHR_materials_transmission: { transmissionFactor: 0.8 }, KHR_materials_volume: { thicknessFactor: 0.5, attenuationDistance: 4, attenuationColor: [0.9, 0.8, 0.7] }, KHR_materials_emissive_strength: { emissiveStrength: 5 }, KHR_materials_specular: { specularFactor: 0.45, specularColorFactor: [0.2, 0.4, 0.6] }, KHR_materials_sheen: { sheenColorFactor: [0.3, 0.2, 0.1], sheenRoughnessFactor: 0.35 }, KHR_materials_iridescence: { iridescenceFactor: 0.55, iridescenceIor: 1.8 }, KHR_materials_anisotropy: { anisotropyStrength: 0.65, anisotropyRotation: 1.1 }, KHR_materials_dispersion: { dispersion: 0.05 } } },
    { name: "flat", extensions: { KHR_materials_unlit: {} } },
  ],
  textures: [{ source: 0, sampler: 0 }],
  samplers: [{ wrapS: 33071, magFilter: 9728 }],
  images: [{ uri: png, name: "pixel" }],
  accessors,
  bufferViews,
  buffers: [{ byteLength: data.length, uri: `data:application/octet-stream;base64,${base64(data)}` }],
};

const bare = structuredClone(document);
for (const material of bare.materials) {
  delete material.normalTexture;
  delete material.occlusionTexture;
  delete material.pbrMetallicRoughness?.baseColorTexture;
}
delete bare.images;
delete bare.textures;
(globalThis as any).self ??= globalThis;
(globalThis as any).ProgressEvent ??= class extends Event {};
const gltf = await new GLTFLoader().parseAsync(JSON.stringify(bare), "");
gltf.scene.updateMatrixWorld(true);
const frame = new THREE.Matrix4().makeRotationX(Math.PI / 2);
const instances: unknown[] = [];
const bounds = new THREE.Box3();
let materials: Record<string, unknown> = {};
gltf.scene.traverse((object: any) => {
  if (!object.geometry) return;
  const association = gltf.parser.associations.get(object) as any;
  const nodeObject = gltf.parser.associations.get(object)?.nodes !== undefined ? object : object.parent;
  const node = (gltf.parser.associations.get(nodeObject) as any).nodes;
  const primitive = association?.primitives ?? 0;
  const matrix = new THREE.Matrix4().multiplyMatrices(frame, object.matrixWorld);
  const position = object.geometry.getAttribute("position");
  const points = Array.from({ length: position.count }, (_, at) => new THREE.Vector3().fromBufferAttribute(position, at));
  points.forEach((point) => bounds.expandByPoint(point.clone().applyMatrix4(matrix)));
  const index = object.geometry.index ? Array.from(object.geometry.index.array as ArrayLike<number>) : points.map((_, at) => at);
  const triangles = object.isMesh ? Array.from({ length: index.length / 3 }, (_, face) => [0, 1, 2].map((corner) => points[index[face * 3 + corner]!]!.toArray())) : null;
  instances.push({ id: `node-${node}-${primitive}`, matrix: matrix.elements, triangles });
  const source = document.meshes[document.nodes[node].mesh].primitives[primitive].material;
  if (source === 0) {
    const m = object.material;
    materials = { baseColor: [...m.color.toArray(), m.opacity === 1 ? 1 : m.opacity], metallic: m.metalness, roughness: m.roughness, emissive: m.emissive.toArray(), emissiveStrength: m.emissiveIntensity, ior: m.ior, clearcoat: m.clearcoat, clearcoatRoughness: m.clearcoatRoughness, transmission: m.transmission, thickness: m.thickness, attenuationDistance: m.attenuationDistance, attenuationColor: m.attenuationColor.toArray(), specular: m.specularIntensity, specularColor: m.specularColor.toArray(), sheenColor: m.sheenColor.toArray(), sheenRoughness: m.sheenRoughness, iridescence: m.iridescence, iridescenceIor: m.iridescenceIOR, anisotropy: m.anisotropy, anisotropyRotation: m.anisotropyRotation, dispersion: m.dispersion };
  }
});
const clips = gltf.animations.map((clip) => ({ name: clip.name, duration: clip.duration, channels: clip.tracks.length }));
writeFileSync(join(out, "assembly.json"), JSON.stringify({ reference: `three.js r${THREE.REVISION} GLTFLoader`, document, expected: { instances, material: materials, clips, bounds: [bounds.min.toArray(), bounds.max.toArray()] } }, null, 1) + "\n");
console.log(cases.length, "meshopt cases;", instances.length, "instances");
