// 🧪 Deterministic generator of the glTF editor acceptance files. Run: repo capacity run --memory=1024 -- repo tools exec --light bun -- <this file>
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { Document, NodeIO, type Material, type Node, type Primitive } from '@gltf-transform/core';
import { EXTMeshoptCompression, EXTTextureWebP, KHRDracoMeshCompression, KHRMaterialsVariants, KHRMeshQuantization, KHRTextureTransform } from '@gltf-transform/extensions';
import { draco, meshopt, quantize } from '@gltf-transform/functions';
import draco3d from 'draco3d';
import { MeshoptDecoder, MeshoptEncoder } from 'meshoptimizer';
import sharp from 'sharp';
import { zipSync } from 'fflate';
import { Box3 } from 'three';
import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js';
import * as gltfValidator from 'gltf-validator';

const TICKET = join(import.meta.dir, '..');
export const OUT = `${TICKET}/🗑️generated/acceptance`;
const EXTENSIONS = [EXTMeshoptCompression, EXTTextureWebP, KHRDracoMeshCompression, KHRMaterialsVariants, KHRMeshQuantization, KHRTextureTransform];
const TOL = 1e-5;
const MTIME = new Date(2026, 0, 1);

export type Facts = Record<string, any>;
type V3 = [number, number, number];
type Geo = { position: Float32Array; normal?: Float32Array; uv?: Float32Array; index: Uint32Array };

//#region 🧱️Geometry
function box(h: number, withNormals = true, withUv = true): Geo {
  const position: number[] = [], normal: number[] = [], uv: number[] = [], index: number[] = [];
  for (let a = 0; a < 3; a++) for (const s of [-1, 1]) {
    const u = (a + 1) % 3, v = (a + 2) % 3, base = position.length / 3;
    for (const [su, sv] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) {
      const p = [0, 0, 0], n = [0, 0, 0];
      p[a] = s * h; p[u] = su * h; p[v] = sv * h; n[a] = s;
      position.push(...p); normal.push(...n); uv.push((su + 1) / 2, (sv + 1) / 2);
    }
    index.push(...(s > 0 ? [0, 1, 2, 0, 2, 3] : [0, 2, 1, 0, 3, 2]).map((i) => base + i));
  }
  return {
    position: Float32Array.from(position), index: Uint32Array.from(index),
    ...(withNormals ? { normal: Float32Array.from(normal) } : {}), ...(withUv ? { uv: Float32Array.from(uv) } : {}),
  };
}
function sphere(r: number, seg: number, rings: number): Geo {
  const position: number[] = [], normal: number[] = [], uv: number[] = [], index: number[] = [];
  for (let j = 0; j <= rings; j++) for (let i = 0; i <= seg; i++) {
    const th = (j / rings) * Math.PI, ph = (i / seg) * 2 * Math.PI;
    const x = Math.sin(th) * Math.cos(ph), y = Math.cos(th), z = Math.sin(th) * Math.sin(ph);
    position.push(r * x, r * y, r * z); normal.push(x, y, z); uv.push(i / seg, j / rings);
  }
  for (let j = 0; j < rings; j++) for (let i = 0; i < seg; i++) {
    const a = j * (seg + 1) + i, b = a + seg + 1;
    index.push(a, b, a + 1, a + 1, b, b + 1);
  }
  return { position: Float32Array.from(position), normal: Float32Array.from(normal), uv: Float32Array.from(uv), index: Uint32Array.from(index) };
}
function grid(nx: number, ny: number, size: number): Geo {
  const cols = nx + 1, position = new Float32Array(cols * (ny + 1) * 3), normal = new Float32Array(cols * (ny + 1) * 3), uv = new Float32Array(cols * (ny + 1) * 2);
  const height = (x: number, z: number) => 0.25 * Math.sin(x * 2) * Math.cos(z * 3);
  for (let j = 0; j <= ny; j++) for (let i = 0; i <= nx; i++) {
    const k = j * cols + i, x = (i / nx - 0.5) * size, z = (j / ny - 0.5) * size;
    const dx = 0.5 * Math.cos(x * 2) * Math.cos(z * 3), dz = -0.75 * Math.sin(x * 2) * Math.sin(z * 3);
    const len = Math.hypot(dx, 1, dz);
    position.set([x, height(x, z), z], k * 3);
    normal.set([-dx / len, 1 / len, -dz / len], k * 3);
    uv.set([i / nx, j / ny], k * 2);
  }
  const index = new Uint32Array(nx * ny * 6);
  let o = 0;
  for (let j = 0; j < ny; j++) for (let i = 0; i < nx; i++) {
    const a = j * cols + i, b = a + cols;
    index.set([a, b, a + 1, a + 1, b, b + 1], o); o += 6;
  }
  return { position, normal, uv, index };
}
//#endregion 🧱️Geometry

//#region 🖼️Textures (sharp encodes PNG, JPEG and WebP, all deterministic)
async function pixels(size: number, k: number, noise: number): Promise<Buffer> {
  const out = Buffer.alloc(size * size * 3);
  let s = 1000 + k * 7919;
  const rand = () => ((s = (s * 1103515245 + 12345) >>> 0) >>> 16) & 0xff;
  for (let y = 0; y < size; y++) for (let x = 0; x < size; x++) {
    const stripe = ((x >> 6) + (y >> 6)) & 1, o = (y * size + x) * 3;
    const n = noise ? rand() % noise : 0;
    out[o] = Math.min(255, ((x >> 2) + 37 * k) & 255) + n;
    out[o + 1] = Math.min(255, ((y >> 2) + 61 * k) & 255) + n;
    out[o + 2] = Math.min(255, (stripe ? 200 : 60) + ((x ^ y) >> 5 & 31)) + n;
  }
  return out;
}
const TEXTURE_SIZE = 2048;
// 🎚️ Per material: PNG with noise (large), flat PNG (small), JPEG (small); sized for about 10 MB in total.
const KINDS: Array<'png' | 'jpeg'> = ['png', 'jpeg', 'png', 'jpeg', 'png', 'jpeg'];
const NOISE = [2, 4, 0, 4, 0, 4];
async function encodeTexture(k: number, format: 'png' | 'jpeg' | 'webp', noise: number): Promise<Uint8Array> {
  const raw = await pixels(TEXTURE_SIZE, k, noise);
  const img = sharp(raw, { raw: { width: TEXTURE_SIZE, height: TEXTURE_SIZE, channels: 3 } });
  const buf = format === 'png' ? await img.png({ compressionLevel: 9 }).toBuffer()
    : format === 'jpeg' ? await img.jpeg({ quality: 90 }).toBuffer() : await img.webp({ quality: 85 }).toBuffer();
  return new Uint8Array(buf);
}
//#endregion 🖼️Textures

//#region 🏗️Builders
const acc = (doc: Document, type: 'SCALAR' | 'VEC2' | 'VEC3' | 'VEC4', array: ArrayLike<number>) => doc.createAccessor().setType(type).setArray(Array.isArray(array) ? Float32Array.from(array) : (array as any)).setBuffer(doc.getRoot().listBuffers()[0] ?? doc.createBuffer());
function prim(doc: Document, g: Geo, material?: Material): Primitive {
  const p = doc.createPrimitive().setAttribute('POSITION', acc(doc, 'VEC3', g.position)).setIndices(acc(doc, 'SCALAR', g.index));
  if (g.normal) p.setAttribute('NORMAL', acc(doc, 'VEC3', g.normal));
  if (g.uv) p.setAttribute('TEXCOORD_0', acc(doc, 'VEC2', g.uv));
  if (material) p.setMaterial(material);
  return p;
}
function meshNode(doc: Document, name: string | undefined, g: Geo, material: Material | undefined, t: V3 = [0, 0, 0]): Node {
  const mesh = doc.createMesh(name).addPrimitive(prim(doc, g, material));
  return doc.createNode(name).setTranslation(t).setMesh(mesh);
}
function triangleModel(): Document {
  const doc = new Document();
  doc.createScene('Scene').addChild(meshNode(doc, 'Cube', box(0.5), doc.createMaterial('Cube').setBaseColorFactor([0.8, 0.3, 0.2, 1])));
  return doc;
}
function millionTriangles(): Document {
  const doc = new Document();
  const mat = doc.createMaterial('Terrain').setBaseColorFactor([0.4, 0.6, 0.3, 1]).setRoughnessFactor(0.8);
  doc.createScene('Terrain').addChild(meshNode(doc, 'Terrain', grid(500, 1000, 10), mat));
  return doc;
}
function tenThousandNodes(): Document {
  const doc = new Document();
  const material = doc.createMaterial('Tile').setBaseColorFactor([0.9, 0.9, 0.9, 1]);
  const tile = doc.createMesh('Tile').addPrimitive(prim(doc, box(0.1), material));
  const scene = doc.createScene('Forest');
  for (let c = 0; c < 100; c++) {
    let parent: Node | null = null;
    for (let d = 0; d < 100; d++) {
      const node = doc.createNode(`chain-${c}-${d}`).setTranslation([c * 0.25 - 12.5, 0.1, d * 0.25 - 12.5]).setMesh(tile);
      if (parent) parent.addChild(node); else scene.addChild(node);
      parent = node;
    }
  }
  return doc;
}
async function texturedModel(format: 'mixed' | 'webp'): Promise<Document> {
  const doc = new Document();
  if (format === 'webp') doc.createExtension(EXTTextureWebP).setRequired(true);
  const scene = doc.createScene('Textured spheres');
  const spin = doc.createAnimation('Spin');
  const times = acc(doc, 'SCALAR', [0, 1, 2, 3, 4]);
  for (let i = 0; i < 6; i++) {
    const kind: 'png' | 'jpeg' | 'webp' = format === 'webp' ? 'webp' : KINDS[i];
    const tex = doc.createTexture(`texture-${i}`).setImage(await encodeTexture(i, kind, NOISE[i])).setMimeType(`image/${kind}`);
    const material = doc.createMaterial(`material-${i}`).setBaseColorTexture(tex).setMetallicFactor(0.1).setRoughnessFactor(0.5);
    const node = meshNode(doc, `sphere-${i}`, sphere(1, 192, 96), material, [(i % 3) * 2.4 - 2.4, 0, i < 3 ? 0 : -2.4]);
    scene.addChild(node);
    const sampler = doc.createAnimationSampler().setInput(times).setOutput(acc(doc, 'VEC4', spinValues(i)));
    spin.addSampler(sampler).addChannel(doc.createAnimationChannel().setTargetNode(node).setTargetPath('rotation').setSampler(sampler));
  }
  return doc;
}
function spinValues(i: number): number[] {
  return [0, 1, 2, 3, 4].flatMap((t) => { const a = (t / 4) * 2 * Math.PI + i * 0.3, s = Math.sin(a / 2), c = Math.cos(a / 2); return [0, s, 0, c]; });
}
function variantsModel(): Document {
  const doc = new Document();
  const ext = doc.createExtension(KHRMaterialsVariants);
  const names = ['Red', 'Green', 'Blue'];
  const variants = names.map((n) => ext.createVariant(n));
  const colors = [[0.9, 0.1, 0.1], [0.1, 0.8, 0.2], [0.1, 0.3, 0.95]];
  const mats = colors.map((c, i) => doc.createMaterial(`mat-${names[i]}`).setBaseColorFactor([...c, 1]));
  const base = doc.createMaterial('Default').setBaseColorFactor([0.6, 0.6, 0.6, 1]);
  const scene = doc.createScene('Variants');
  for (let i = 0; i < 3; i++) {
    const p = prim(doc, box(0.5), base);
    const list = ext.createMappingList();
    names.forEach((_, k) => list.addMapping(ext.createMapping().addVariant(variants[k]).setMaterial(mats[k])));
    p.setExtension('KHR_materials_variants', list);
    const mesh = doc.createMesh(`box-${i}`).addPrimitive(p);
    scene.addChild(doc.createNode(`box-${i}`).setTranslation([i * 1.5 - 1.5, 0, 0]).setMesh(mesh));
  }
  return doc;
}
function twoScenesModel(): Document {
  const doc = new Document();
  doc.createScene('Box scene').addChild(meshNode(doc, 'Box', box(0.5), doc.createMaterial('Box').setBaseColorFactor([0.2, 0.5, 0.9, 1])));
  doc.createScene('Sphere scene').addChild(meshNode(doc, 'Sphere', sphere(0.7, 32, 16), doc.createMaterial('Sphere').setBaseColorFactor([0.9, 0.8, 0.2, 1])));
  return doc;
}
function plainModel(): Document {
  const doc = new Document();
  doc.createScene().addChild(doc.createNode().setMesh(doc.createMesh().addPrimitive(prim(doc, box(0.5, false, false)))));
  return doc;
}
function emptyModel(): Document {
  const doc = new Document();
  doc.createScene();
  return doc;
}
//#endregion 🏗️Builders

//#region 🧩GLB container
function parseGlb(b: Uint8Array): { json: any; bin: Uint8Array } {
  const dv = new DataView(b.buffer, b.byteOffset, b.byteLength), jl = dv.getUint32(12, true);
  const json = JSON.parse(new TextDecoder().decode(b.subarray(20, 20 + jl)));
  const at = 20 + jl + 8, bl = dv.getUint32(20 + jl, true);
  return { json, bin: b.subarray(at, at + bl) };
}
function buildGlb(json: any, bin: Uint8Array): Uint8Array {
  const js = new TextEncoder().encode(JSON.stringify(json)), jp = (4 - (js.length % 4)) % 4, bp = (4 - (bin.length % 4)) % 4;
  const total = 12 + 8 + js.length + jp + 8 + bin.length + bp, out = new Uint8Array(total), dv = new DataView(out.buffer);
  dv.setUint32(0, 0x46546c67, true); dv.setUint32(4, 2, true); dv.setUint32(8, total, true);
  dv.setUint32(12, js.length + jp, true); dv.setUint32(16, 0x4e4f534a, true);
  out.set(js, 20); out.fill(0x20, 20 + js.length, 20 + js.length + jp);
  const bo = 20 + js.length + jp;
  dv.setUint32(bo, bin.length + bp, true); dv.setUint32(bo + 4, 0x004e4942, true);
  out.set(bin, bo + 8);
  return out;
}
//#endregion 🧩GLB container

//#region 📐Facts (gltf-transform and three.js, computed independently)
const mul = (a: number[], b: number[]) => {
  const o = new Array(16).fill(0);
  for (let c = 0; c < 4; c++) for (let r = 0; r < 4; r++) { let s = 0; for (let k = 0; k < 4; k++) s += a[k * 4 + r] * b[c * 4 + k]; o[c * 4 + r] = s; }
  return o;
};
const round = (n: number) => Number(n.toFixed(6));
const byName = (a: any, b: any) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0);

export async function gltfTransformFacts(doc: Document): Promise<Facts> {
  const root = doc.getRoot();
  const meshes = root.listMeshes(), prims = meshes.flatMap((m) => m.listPrimitives());
  const triOf = (p: Primitive) => (p.getMode() === 4 ? (p.getIndices()?.getCount() ?? p.getAttribute('POSITION')!.getCount()) / 3 : 0);
  const sceneTriangles = root.listScenes().reduce((sum, s) => {
    const visit = (n: Node): number => n.listChildren().reduce((t, c) => t + visit(c), (n.getMesh()?.listPrimitives() ?? []).reduce((t, p) => t + triOf(p), 0));
    return sum + s.listChildren().reduce((t, n) => t + visit(n), 0);
  }, 0);
  const min = [Infinity, Infinity, Infinity], max = [-Infinity, -Infinity, -Infinity];
  const scene = root.getDefaultScene() ?? root.listScenes()[0];
  const addBounds = (n: Node, parent: number[]) => {
    const m = mul(parent, n.getMatrix());
    for (const p of n.getMesh()?.listPrimitives() ?? []) {
      const pos = p.getAttribute('POSITION')!, e: number[] = [];
      for (let i = 0; i < pos.getCount(); i++) {
        const [x, y, z] = pos.getElement(i, e);
        const w = [m[0] * x + m[4] * y + m[8] * z + m[12], m[1] * x + m[5] * y + m[9] * z + m[13], m[2] * x + m[6] * y + m[10] * z + m[14]];
        for (let k = 0; k < 3; k++) { min[k] = Math.min(min[k], w[k]); max[k] = Math.max(max[k], w[k]); }
      }
    }
    n.listChildren().forEach((c) => addBounds(c, m));
  };
  scene?.listChildren().forEach((n) => addBounds(n, [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]));
  const variants = (root.listExtensionsUsed().find((e) => e.extensionName === 'KHR_materials_variants') as any)?.listVariants().map((v: any) => v.getName()) ?? [];
  return {
    scenes: root.listScenes().length, nodes: root.listNodes().length, meshes: meshes.length, primitives: prims.length,
    triangles: prims.reduce((s, p) => s + triOf(p), 0), sceneTriangles, materials: root.listMaterials().length,
    textures: root.listTextures().length, animations: root.listAnimations().map((a) => ({ name: a.getName(), channels: a.listChannels().length })).sort(byName),
    skins: root.listSkins().length, morphTargets: prims.reduce((s, p) => s + p.listTargets().length, 0), cameras: root.listCameras().length,
    extensionsUsed: root.listExtensionsUsed().map((e) => e.extensionName).sort(), extensionsRequired: root.listExtensionsRequired().map((e) => e.extensionName).sort(),
    variants, mappedPrimitives: prims.filter((p) => p.getExtension('KHR_materials_variants')).length,
    bounds: min[0] === Infinity ? null : { min: min.map(round), max: max.map(round) },
  };
}

export async function threeFacts(gltf: any): Promise<Facts> {
  const j = gltf.parser.json, prims: any[] = (j.meshes ?? []).flatMap((m: any) => m.primitives);
  const meshesInScenes: any[] = [];
  for (const s of gltf.scenes) s.traverse((o: any) => { if (o.isMesh) meshesInScenes.push(o); });
  const triOf = (g: any) => (g.index ? g.index.count : g.attributes.position.count) / 3;
  const accessorCount = (i: number) => j.accessors[i].count;
  const box3 = new Box3().setFromObject(gltf.scene, true);
  return {
    scenes: gltf.scenes.length, nodes: (j.nodes ?? []).length, meshes: (j.meshes ?? []).length, primitives: prims.length,
    triangles: prims.reduce((s: number, p: any) => s + ((p.mode ?? 4) === 4 ? accessorCount(p.indices ?? p.attributes.POSITION) / 3 : 0), 0),
    sceneTriangles: meshesInScenes.reduce((s, m) => s + triOf(m.geometry), 0),
    materials: (j.materials ?? []).length, textures: (j.textures ?? []).length,
    animations: gltf.animations.map((a: any) => ({ name: a.name, channels: a.tracks.length })).sort(byName),
    skins: (j.skins ?? []).length, morphTargets: prims.reduce((s, p) => s + (p.targets?.length ?? 0), 0), cameras: (j.cameras ?? []).length,
    extensionsUsed: [...(j.extensionsUsed ?? [])].sort(), extensionsRequired: [...(j.extensionsRequired ?? [])].sort(),
    variants: j.extensions?.KHR_materials_variants?.variants?.map((v: any) => v.name) ?? [],
    mappedPrimitives: prims.filter((p) => p.extensions?.KHR_materials_variants).length,
    bounds: box3.isEmpty() ? null : { min: box3.min.toArray().map(round), max: box3.max.toArray().map(round) },
  };
}

// 🖼️ Image size for the three.js ImageBitmap shim (PNG, JPEG, WebP headers).
export function imageSize(b: Uint8Array): [number, number] {
  const dv = new DataView(b.buffer, b.byteOffset, b.byteLength);
  if (dv.getUint32(0) === 0x89504e47) return [dv.getUint32(16), dv.getUint32(20)];
  if (b[0] === 0xff && b[1] === 0xd8) {
    let o = 2;
    while (o < b.length) {
      if (b[o] !== 0xff) { o++; continue; }
      const m = b[o + 1];
      if (m >= 0xc0 && m <= 0xcf && m !== 0xc4 && m !== 0xc8 && m !== 0xcc) return [dv.getUint16(o + 7), dv.getUint16(o + 5)];
      o += 2 + dv.getUint16(o + 2);
    }
  }
  const tag = (s: number) => String.fromCharCode(...b.subarray(s, s + 4));
  if (tag(0) === 'RIFF' && tag(8) === 'WEBP') {
    if (tag(12) === 'VP8 ') return [dv.getUint16(26, true) & 0x3fff, dv.getUint16(28, true) & 0x3fff];
    if (tag(12) === 'VP8L') { const bits = dv.getUint32(21, true); return [(bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1]; }
    if (tag(12) === 'VP8X') return [1 + (b[24] | (b[25] << 8) | (b[26] << 16)), 1 + (b[27] | (b[28] << 8) | (b[29] << 16))];
  }
  throw new Error('unknown image format');
}
function installShims() {
  const g = globalThis as any;
  if (!g.ProgressEvent) g.ProgressEvent = class extends Event { constructor(type: string, init: any = {}) { super(type); Object.assign(this, init); } };
  if (!g.createImageBitmap) g.createImageBitmap = async (blob: Blob) => {
    const [width, height] = imageSize(new Uint8Array(await blob.arrayBuffer()));
    return { width, height, close() {} };
  };
}
function parseThree(input: ArrayBuffer | string): Promise<any> {
  installShims();
  const loader = new GLTFLoader();
  loader.setMeshoptDecoder(MeshoptDecoder);
  return new Promise((resolve, reject) => loader.parse(input, '', resolve, reject));
}
// 📦 A .gltf is handed to three.js with its buffers and images inlined as data URIs, so no file fetch is needed.
function inlineResources(json: any, read: (uri: string) => Uint8Array): string {
  const copy = structuredClone(json);
  for (const b of copy.buffers ?? []) if (b.uri) b.uri = `data:application/octet-stream;base64,${Buffer.from(read(b.uri)).toString('base64')}`;
  for (const i of copy.images ?? []) if (i.uri) i.uri = `data:${i.uri.endsWith('.png') ? 'image/png' : 'image/jpeg'};base64,${Buffer.from(read(i.uri)).toString('base64')}`;
  return JSON.stringify(copy);
}
export function same(a: any, b: any): boolean {
  if (typeof a === 'number' && typeof b === 'number') return Math.abs(a - b) <= TOL * (1 + Math.abs(a));
  if (Array.isArray(a) && Array.isArray(b)) return a.length === b.length && a.every((v, i) => same(v, b[i]));
  if (a && b && typeof a === 'object' && typeof b === 'object') return same(Object.keys(a).sort(), Object.keys(b).sort()) && Object.keys(a).every((k) => same(a[k], b[k]));
  return a === b;
}
// 🔍 Returns the facts of one file as read by both libraries, plus the differences between them.
export async function factsOf(io: NodeIO, file: string, bytes?: Uint8Array, meshoptDecode = false, threeSkip = ''): Promise<any> {
  const isGltf = file.endsWith('.gltf');
  const out: any = { gltfTransform: null, three: null, threeSkipped: threeSkip, diffs: [] as string[], errors: {} as Record<string, string> };
  if (threeSkip) {
    try {
      out.gltfTransform = await gltfTransformFacts(isGltf ? await io.read(file) : await io.readBinary(bytes!));
    } catch (e: any) { out.errors.gltfTransform = String(e.message ?? e).slice(0, 200); }
    return out;
  }
  try {
    const doc = isGltf ? await io.read(file) : await io.readBinary(bytes!);
    out.gltfTransform = await gltfTransformFacts(doc);
  } catch (e: any) { out.errors.gltfTransform = String(e.message ?? e).slice(0, 200); }
  try {
    const gltf = isGltf
      ? await parseThree(inlineResources(JSON.parse(readFileSync(file, 'utf8')), (uri) => readFileSync(join(dirname(file), uri))), meshoptDecode)
      : await parseThree(bytes!.slice().buffer, meshoptDecode);
    out.three = await threeFacts(gltf);
  } catch (e: any) { out.errors.three = String(e.message ?? e).slice(0, 200); }
  if (out.gltfTransform && out.three) {
    for (const k of Object.keys(out.gltfTransform)) if (!same(out.gltfTransform[k], out.three[k])) out.diffs.push(`${k}: gltf-transform ${JSON.stringify(out.gltfTransform[k])} != three ${JSON.stringify(out.three[k])}`);
  }
  return out;
}
//#endregion 📐Facts

//#region ✅️Validation (Khronos glTF validator, as in the examples lane)
export async function validateSaved(file: string, bytes?: Uint8Array) {
  const summary = (r: any) => ({ errors: r.issues.numErrors, warnings: r.issues.numWarnings, messages: r.issues.messages.map((m: any) => `${m.severity}:${m.code}`).sort() });
  if (file.endsWith('.gltf')) {
    const externalResourceFunction = async (uri: string) => new Uint8Array(readFileSync(join(dirname(file), decodeURIComponent(uri))));
    return summary(await gltfValidator.validateString(readFileSync(file, 'utf8'), { externalResourceFunction }));
  }
  return summary(await gltfValidator.validateBytes(bytes!));
}
//#endregion ✅️Validation

//#region 🧪Jobs
export function makeIo(): Promise<NodeIO> {
  return (async () => {
    await MeshoptEncoder.ready;
    await MeshoptDecoder.ready;
    const io = new NodeIO().registerExtensions(EXTENSIONS).registerDependencies({
      'draco3d.encoder': await draco3d.createEncoderModule(),
      'draco3d.decoder': await draco3d.createDecoderModule(),
      'meshopt.encoder': MeshoptEncoder,
      'meshopt.decoder': MeshoptDecoder,
    });
    return io;
  })();
}
const rss = () => `${Math.round(process.memoryUsage().rss / 1048576)} MB rss`;

export async function main() {
  const io = await makeIo();
  mkdirSync(OUT, { recursive: true });
  const log: string[] = [];
  const say = (s: string) => { log.push(s); console.log(s); };
  const finish = (file: string, facts: any, extra: Record<string, any> = {}) => {
    const ok = facts.diffs.length === 0 && Object.keys(facts.errors).length === 0;
    say(`  ${file}: ${ok ? 'AGREE' : 'DISAGREE'} ${JSON.stringify(facts.errors)} ${facts.diffs.join(' | ')}`);
    return ok;
  };
  const writeExpected = (path: string, facts: any, extra: Record<string, any>) => {
    const g = facts.gltfTransform ?? {};
    writeFileSync(path, `${JSON.stringify({ facts: g, threeFacts: facts.three, threeSkipped: facts.threeSkipped, errors: facts.errors, ...extra }, null, 2)}\n`);
  };
  const jobs: Array<[string, () => Promise<{ bytes?: Uint8Array; file: string; meshopt?: boolean; extra?: Record<string, any> }>]> = [
    ['triangles-1m.glb', async () => ({ file: 'triangles-1m.glb', bytes: await io.writeBinary(millionTriangles()) })],
    ['nodes-10k.glb', async () => ({ file: 'nodes-10k.glb', bytes: await io.writeBinary(tenThousandNodes()) })],
    ['textured-10mb.glb', async () => ({ file: 'textured-10mb.glb', bytes: await io.writeBinary(await texturedModel('mixed')) })],
    ['textured-webp.glb', async () => ({ file: 'textured-webp.glb', bytes: await io.writeBinary(await texturedModel('webp')) })],
    ['textured-draco.glb', async () => {
      const d = await texturedModel('mixed');
      await d.transform(draco({ method: 'edgebreaker' }));
      return { file: 'textured-draco.glb', bytes: await io.writeBinary(d), threeSkip: 'three.js DRACOLoader needs a Web Worker and decoder URLs that Bun does not provide; the browser reference page covers it' };
    }],
    ['textured-meshopt.glb', async () => { const d = await texturedModel('mixed'); await d.transform(meshopt({ encoder: MeshoptEncoder })); return { file: 'textured-meshopt.glb', bytes: await io.writeBinary(d), meshopt: true }; }],
    ['textured-quantized.glb', async () => { const d = await texturedModel('mixed'); await d.transform(quantize()); return { file: 'textured-quantized.glb', bytes: await io.writeBinary(d) }; }],
    ['external', async () => {
      const d = await texturedModel('mixed');
      const root = d.getRoot();
      root.listBuffers()[0].setURI('scene.bin');
      root.listTextures().forEach((t, i) => t.setURI(`images/texture-${i}.${i % 2 ? 'jpg' : 'png'}`));
      const jd = await io.writeJSON(d);
      const dir = `${OUT}/external`;
      mkdirSync(`${dir}/images`, { recursive: true });
      for (const [uri, data] of Object.entries(jd.resources)) writeFileSync(join(dir, uri), data as Uint8Array);
      writeFileSync(`${dir}/scene.gltf`, JSON.stringify(jd.json, null, 2));
      const files: Record<string, [Uint8Array, { mtime: Date }]> = {};
      for (const f of ['scene.gltf', 'scene.bin', ...Object.keys(jd.resources).filter((u) => u !== 'scene.bin')]) files[`external/${f}`] = [readFileSync(join(dir, f)), { mtime: MTIME }];
      writeFileSync(`${OUT}/external.zip`, zipSync(files, { level: 6 }));
      return { file: 'external/scene.gltf' };
    }],
    ['unknown-required-extension.glb', async () => {
      const { json, bin } = parseGlb(await io.writeBinary(triangleModel()));
      json.extensionsUsed = ['EXT_acme_unknown'];
      json.extensionsRequired = ['EXT_acme_unknown'];
      json.extensions = { EXT_acme_unknown: { note: 'acceptance fixture' } };
      return { file: 'unknown-required-extension.glb', bytes: buildGlb(json, bin), expectRejected: 'Missing required extension' };
    }],
    ['materials-variants.glb', async () => ({ file: 'materials-variants.glb', bytes: await io.writeBinary(variantsModel()) })],
    ['two-scenes.glb', async () => ({ file: 'two-scenes.glb', bytes: await io.writeBinary(twoScenesModel()) })],
    ['no-materials-normals-names.glb', async () => ({ file: 'no-materials-normals-names.glb', bytes: await io.writeBinary(plainModel()) })],
    ['empty-scene.glb', async () => ({ file: 'empty-scene.glb', bytes: await io.writeBinary(emptyModel()) })],
  ];
  let failures = 0;
  for (const [name, make] of jobs) {
    const started = Date.now();
    const made = await make();
    const path = `${OUT}/${made.file}`;
    if (made.bytes) {
      mkdirSync(dirname(path), { recursive: true });
      writeFileSync(path, made.bytes);
    }
    const facts = await factsOf(io, path, made.bytes, made.meshopt, made.threeSkip ?? '');
    const validation = await validateSaved(path, made.bytes ?? undefined).catch((e: any) => ({ errors: -1, warnings: -1, messages: [String(e.message ?? e)] }));
    const rejectedAsExpected = Boolean(made.expectRejected) && String(facts.errors.gltfTransform ?? '').includes(made.expectRejected);
    const gltfOk = facts.diffs.length === 0 && (Object.keys(facts.errors).length === 0 || rejectedAsExpected);
    const ok = gltfOk && validation.errors >= 0;
    finish(made.file, facts, {});
    say(`  validator: errors=${validation.errors} warnings=${validation.warnings} ${validation.messages.join(',')} ${rss()} ${Date.now() - started} ms`);
    const expectedPath = made.file === 'external/scene.gltf' ? `${OUT}/external/scene.expected.json` : path.replace(/\.glb$/, '.expected.json');
    writeExpected(expectedPath, facts, { file: made.file, validator: { errors: validation.errors, warnings: validation.warnings, messages: validation.messages }, rejectedByGltfTransform: rejectedAsExpected, agreed: ok });
    if (!ok) failures++;
    console.log(`${name} done`);
    made.bytes = undefined;
    (globalThis as any).Bun?.gc(true);
  }
  const zipPath = `${OUT}/external.zip`;
  if (existsSync(zipPath)) {
    say(`  external.zip written: ${readFileSync(zipPath).byteLength} bytes`);
    writeFileSync(`${OUT}/external.expected.json`, readFileSync(`${OUT}/external/scene.expected.json`));
  }
  writeFileSync(`${OUT}/generate.log`, `${log.join('\n')}\n`);
  say(`failures ${failures}`);
  if (failures) process.exit(1);
}

if (import.meta.main) await main();
//#endregion 🧪Jobs
