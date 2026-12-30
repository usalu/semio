// 🧊 Deterministic generator of the stdio.gltf example models. Run: repo tools exec --light bun -- <this file> [example id ...]
import { mkdirSync, writeFileSync } from 'node:fs';
import { deflateSync } from 'node:zlib';
import { Document, NodeIO } from '@gltf-transform/core';
import { KHRLightsPunctual, KHRMaterialsClearcoat, KHRMaterialsEmissiveStrength, KHRTextureTransform } from '@gltf-transform/extensions';
import { Matrix4, Quaternion, Vector3 } from 'three';
import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js';
import * as gltfValidator from 'gltf-validator';

const REPO = '/Users/ueli/Documents/semio';
const EXAMPLES = `${REPO}/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/📚️examples`;
const TICKET = import.meta.dir;
const GENERATED = `${TICKET}/🗑️generated/examples`;
const BUDGET = 300 * 1024;
const EXTENSIONS = [KHRLightsPunctual, KHRMaterialsClearcoat, KHRMaterialsEmissiveStrength, KHRTextureTransform];
const EXT_NAMES = new Map<any, string>([
  [KHRLightsPunctual, 'KHR_lights_punctual'],
  [KHRMaterialsClearcoat, 'KHR_materials_clearcoat'],
  [KHRMaterialsEmissiveStrength, 'KHR_materials_emissive_strength'],
  [KHRTextureTransform, 'KHR_texture_transform'],
]);

type V3 = [number, number, number];
type Geo = { position: number[]; normal: number[]; uv: number[]; index: number[]; tangent?: number[]; joints?: number[]; weights?: number[] };
type Track = { node: any; path: 'translation' | 'rotation' | 'scale' | 'weights'; times: number[]; size: number; values: number[] };
type MatSpec = {
  base?: number[]; metallic?: number; roughness?: number; baseTex?: any; transform?: { offset: number[]; rotation: number; scale: number[] };
  emissive?: number[]; emissiveTex?: any; emissiveStrength?: number; clearcoat?: number; normalTex?: any; normalScale?: number;
  alphaMode?: 'OPAQUE' | 'MASK' | 'BLEND'; alphaCutoff?: number; doubleSided?: boolean;
};
type NodeSpec = { t?: number[]; r?: number[]; mesh?: any; skin?: any; camera?: any; light?: any };
type Facts = Record<string, any>;

const byName = (a: { name: string }, b: { name: string }) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0);
const concat = (parts: Uint8Array[]) => {
  const out = new Uint8Array(parts.reduce((s, p) => s + p.length, 0));
  let o = 0;
  for (const p of parts) { out.set(p, o); o += p.length; }
  return out;
};
const emptyGeo = (): Geo => ({ position: [], normal: [], uv: [], index: [] });
const clamp = (v: number) => Math.max(0, Math.min(255, Math.round(v)));
const qAxis = (axis: V3, angle: number): number[] => new Quaternion().setFromAxisAngle(new Vector3(...axis), angle).toArray();
const dirQuat = (dir: V3): number[] => new Quaternion().setFromUnitVectors(new Vector3(0, 0, -1), new Vector3(...dir).normalize()).toArray();
const rot = (node: any, times: number[], axis: V3, angle: (t: number) => number): Track => ({ node, path: 'rotation', times, size: 4, values: times.flatMap((t) => qAxis(axis, angle(t))) });
const TAU = 2 * Math.PI;

//#region 🧱️Geometry
function boxGeo(c: V3, h: V3): Geo {
  const g = emptyGeo();
  for (let ax = 0; ax < 3; ax++) for (const s of [-1, 1]) {
    const uA = (ax + 1) % 3, vA = (ax + 2) % 3, base = g.position.length / 3;
    for (const [su, sv] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) {
      const p = [0, 0, 0];
      p[ax] = c[ax] + s * h[ax]; p[uA] = c[uA] + su * h[uA]; p[vA] = c[vA] + sv * h[vA];
      g.position.push(...p);
      const n = [0, 0, 0]; n[ax] = s; g.normal.push(...n);
      g.uv.push((su + 1) / 2, (sv + 1) / 2);
    }
    g.index.push(...(s > 0 ? [0, 1, 2, 0, 2, 3] : [0, 2, 1, 0, 3, 2]).map((i) => base + i));
  }
  return g;
}
function sphereGeo(r: number, seg: number, rings: number): Geo {
  const g: Geo = { ...emptyGeo(), tangent: [] };
  for (let j = 0; j <= rings; j++) for (let i = 0; i <= seg; i++) {
    const th = (j / rings) * Math.PI, ph = (i / seg) * TAU;
    const nx = Math.sin(th) * Math.cos(ph), ny = Math.cos(th), nz = Math.sin(th) * Math.sin(ph);
    g.position.push(r * nx, r * ny, r * nz); g.normal.push(nx, ny, nz); g.uv.push(i / seg, j / rings);
    g.tangent!.push(-Math.sin(ph), 0, Math.cos(ph), 1);
  }
  for (let j = 0; j < rings; j++) for (let i = 0; i < seg; i++) {
    const a = j * (seg + 1) + i, b = a + seg + 1;
    g.index.push(a, b, a + 1, a + 1, b, b + 1);
  }
  return g;
}
function latheGeo(seg: number, rings: number, at: (u: number, v: number) => { p: V3; n: V3 }): Geo {
  const g = emptyGeo();
  for (let j = 0; j <= rings; j++) for (let i = 0; i <= seg; i++) {
    const { p, n } = at(i / seg, j / rings);
    g.position.push(...p); g.normal.push(...n); g.uv.push(i / seg, j / rings);
  }
  for (let j = 0; j < rings; j++) for (let i = 0; i < seg; i++) {
    const a = j * (seg + 1) + i, b = a + seg + 1;
    g.index.push(a, a + 1, b, a + 1, b + 1, b);
  }
  return g;
}
const torusGeo = (major: number, minor: number): Geo => latheGeo(64, 20, (u, v) => {
  const a = u * TAU, t = v * TAU, n: V3 = [Math.cos(t) * Math.cos(a), Math.sin(t), -Math.cos(t) * Math.sin(a)];
  return { p: [major * Math.cos(a) + minor * n[0], minor * n[1], -major * Math.sin(a) + minor * n[2]], n };
});
function cylinderGeo(r: number, h: number, seg: number): Geo {
  const g = latheGeo(seg, 1, (u, v) => {
    const a = u * TAU, n: V3 = [Math.cos(a), 0, -Math.sin(a)];
    return { p: [r * n[0], (v - 0.5) * h, r * n[2]], n };
  });
  for (const s of [1, -1]) {
    const base = g.position.length / 3;
    g.position.push(0, (s * h) / 2, 0); g.normal.push(0, s, 0); g.uv.push(0.5, 0.5);
    for (let i = 0; i <= seg; i++) {
      const a = (i / seg) * TAU;
      g.position.push(r * Math.cos(a), (s * h) / 2, -r * Math.sin(a)); g.normal.push(0, s, 0); g.uv.push(0.5 + Math.cos(a) / 2, 0.5 + Math.sin(a) / 2);
    }
    for (let i = 0; i < seg; i++) g.index.push(...(s > 0 ? [base, base + 1 + i, base + 2 + i] : [base, base + 2 + i, base + 1 + i]));
  }
  return g;
}
//#endregion 🧱️Geometry

//#region 🖼️Procedural textures (PNG, RGBA 8 bit, deterministic)
const CRC = (() => {
  const t = new Uint32Array(256);
  for (let n = 0; n < 256; n++) { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; t[n] = c >>> 0; }
  return t;
})();
function crc32(bytes: Uint8Array): number {
  let c = 0xffffffff;
  for (const b of bytes) c = CRC[(c ^ b) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}
function pngChunk(type: string, data: Uint8Array): Uint8Array {
  const out = new Uint8Array(12 + data.length), dv = new DataView(out.buffer);
  dv.setUint32(0, data.length);
  out.set(new TextEncoder().encode(type), 4);
  out.set(data, 8);
  dv.setUint32(8 + data.length, crc32(out.subarray(4, 8 + data.length)));
  return out;
}
function png(size: number, px: (x: number, y: number) => number[]): Uint8Array {
  const stride = size * 4 + 1, raw = new Uint8Array(stride * size);
  for (let y = 0; y < size; y++) for (let x = 0; x < size; x++) {
    const c = px(x, y), o = y * stride + 1 + x * 4;
    for (let k = 0; k < 4; k++) raw[o + k] = clamp(c[k]);
  }
  const ihdr = new Uint8Array(13), dv = new DataView(ihdr.buffer);
  dv.setUint32(0, size); dv.setUint32(4, size); ihdr[8] = 8; ihdr[9] = 6;
  return concat([Uint8Array.of(137, 80, 78, 71, 13, 10, 26, 10), pngChunk('IHDR', ihdr), pngChunk('IDAT', deflateSync(raw, { level: 9 })), pngChunk('IEND', new Uint8Array(0))]);
}
function normalPx(x: number, y: number): number[] {
  const a = TAU / 32, dx = a * Math.cos(a * x) * Math.sin(a * y), dy = a * Math.sin(a * x) * Math.cos(a * y);
  const nx = -2 * dx, ny = -2 * dy, nz = 1, l = Math.hypot(nx, ny, nz);
  return [((nx / l) * 0.5 + 0.5) * 255, ((ny / l) * 0.5 + 0.5) * 255, ((nz / l) * 0.5 + 0.5) * 255, 255];
}
//#endregion 🖼️Procedural textures

//#region 🧰️Kit: typed helpers over @gltf-transform/core that count what they create
class Kit {
  readonly doc = new Document();
  readonly buffer = this.doc.createBuffer();
  readonly scene = this.doc.createScene('Scene');
  readonly used = new Set<string>();
  readonly counts = { nodes: 0, meshes: 0, primitives: 0, materials: 0, textures: 0, skins: 0, morphTargets: 0 };
  readonly animations: { name: string; channels: number }[] = [];
  readonly lights: string[] = [];
  readonly cameras: { name: string; type: string }[] = [];
  private readonly geoCache = new Map<Geo, Record<string, any>>();

  acc(type: string, array: Float32Array | Uint16Array | Uint32Array): any {
    return this.doc.createAccessor().setType(type).setArray(array).setBuffer(this.buffer);
  }
  ext(cls: any): any {
    this.used.add(EXT_NAMES.get(cls)!);
    return this.doc.createExtension(cls);
  }
  texture(name: string, bytes: Uint8Array): any {
    this.counts.textures++;
    return this.doc.createTexture(name).setMimeType('image/png').setImage(bytes);
  }
  material(name: string, s: MatSpec): any {
    const m = this.doc.createMaterial(name).setBaseColorFactor(s.base ?? [1, 1, 1, 1]).setMetallicFactor(s.metallic ?? 0).setRoughnessFactor(s.roughness ?? 0.5);
    if (s.baseTex) {
      m.setBaseColorTexture(s.baseTex);
      if (s.transform) {
        const tt = this.ext(KHRTextureTransform).createTransform().setOffset(s.transform.offset).setRotation(s.transform.rotation).setScale(s.transform.scale);
        m.getBaseColorTextureInfo()!.setExtension('KHR_texture_transform', tt);
      }
    }
    if (s.emissive) m.setEmissiveFactor(s.emissive as V3);
    if (s.emissiveTex) m.setEmissiveTexture(s.emissiveTex);
    if (s.emissiveStrength !== undefined) m.setExtension('KHR_materials_emissive_strength', this.ext(KHRMaterialsEmissiveStrength).createEmissiveStrength().setEmissiveStrength(s.emissiveStrength));
    if (s.clearcoat !== undefined) m.setExtension('KHR_materials_clearcoat', this.ext(KHRMaterialsClearcoat).createClearcoat().setClearcoatFactor(s.clearcoat));
    if (s.normalTex) m.setNormalTexture(s.normalTex).setNormalScale(s.normalScale ?? 1);
    if (s.alphaMode) m.setAlphaMode(s.alphaMode);
    if (s.alphaCutoff !== undefined) m.setAlphaCutoff(s.alphaCutoff);
    if (s.doubleSided) m.setDoubleSided(true);
    this.counts.materials++;
    return m;
  }
  private geometry(g: Geo): Record<string, any> {
    let c = this.geoCache.get(g);
    if (!c) {
      c = { POSITION: this.acc('VEC3', Float32Array.from(g.position)), NORMAL: this.acc('VEC3', Float32Array.from(g.normal)), TEXCOORD_0: this.acc('VEC2', Float32Array.from(g.uv)), indices: this.acc('SCALAR', Uint32Array.from(g.index)) };
      if (g.tangent) c.TANGENT = this.acc('VEC4', Float32Array.from(g.tangent));
      if (g.joints) { c.JOINTS_0 = this.acc('VEC4', Uint16Array.from(g.joints)); c.WEIGHTS_0 = this.acc('VEC4', Float32Array.from(g.weights!)); }
      this.geoCache.set(g, c);
    }
    return c;
  }
  mesh(name: string, g: Geo, mat: any, targets: number[][] = [], targetNames: string[] = []): any {
    const acc = this.geometry(g);
    const p = this.doc.createPrimitive().setMaterial(mat).setIndices(acc.indices);
    for (const key of ['POSITION', 'NORMAL', 'TANGENT', 'TEXCOORD_0', 'JOINTS_0', 'WEIGHTS_0']) if (acc[key]) p.setAttribute(key, acc[key]);
    for (const t of targets) p.addTarget(this.doc.createPrimitiveTarget().setAttribute('POSITION', this.acc('VEC3', Float32Array.from(t.map((v, i) => v - g.position[i])))));
    const m = this.doc.createMesh(name).addPrimitive(p);
    if (targets.length) m.setWeights(targets.map(() => 0)).setExtras({ targetNames });
    this.counts.meshes++; this.counts.primitives++; this.counts.morphTargets += targets.length;
    return m;
  }
  node(name: string, parent?: any, s: NodeSpec = {}): any {
    const n = this.doc.createNode(name);
    if (s.t) n.setTranslation(s.t as V3);
    if (s.r) n.setRotation(s.r as [number, number, number, number]);
    if (s.mesh) n.setMesh(s.mesh);
    if (s.skin) n.setSkin(s.skin);
    if (s.camera) n.setCamera(s.camera);
    if (s.light) n.setExtension('KHR_lights_punctual', s.light);
    (parent ?? this.scene).addChild(n);
    this.counts.nodes++;
    return n;
  }
  light(name: string, type: 'directional' | 'point' | 'spot', o: { color: number[]; intensity: number; range?: number; inner?: number; outer?: number }): any {
    const l = this.ext(KHRLightsPunctual).createLight(name).setType(type).setColor(o.color).setIntensity(o.intensity);
    if (o.range !== undefined) l.setRange(o.range);
    if (type === 'spot') l.setInnerConeAngle(o.inner!).setOuterConeAngle(o.outer!);
    this.lights.push(type);
    return l;
  }
  camera(name: string, type: 'perspective' | 'orthographic', o: Record<string, number>): any {
    const c = this.doc.createCamera(name).setType(type).setZNear(o.znear).setZFar(o.zfar);
    if (type === 'perspective') c.setYFov(o.yfov); else c.setXMag(o.xmag).setYMag(o.ymag);
    this.cameras.push({ name, type });
    return c;
  }
  skin(name: string, joints: any[], inverseBind: number[][]): any {
    const s = this.doc.createSkin(name);
    for (const j of joints) s.addJoint(j);
    s.setInverseBindMatrices(this.acc('MAT4', Float32Array.from(inverseBind.flat())));
    this.counts.skins++;
    return s;
  }
  animate(name: string, tracks: Track[]): void {
    const anim = this.doc.createAnimation(name);
    for (const t of tracks) {
      const type = t.path === 'weights' ? 'SCALAR' : t.size === 3 ? 'VEC3' : 'VEC4';
      const sampler = this.doc.createAnimationSampler().setInterpolation('LINEAR').setInput(this.acc('SCALAR', Float32Array.from(t.times))).setOutput(this.acc(type, Float32Array.from(t.values)));
      anim.addSampler(sampler).addChannel(this.doc.createAnimationChannel().setTargetNode(t.node).setTargetPath(t.path).setSampler(sampler));
    }
    this.animations.push({ name, channels: tracks.length });
  }
  facts(id: string): Facts {
    return {
      id, nodes: this.counts.nodes, meshes: this.counts.meshes, primitives: this.counts.primitives, materials: this.counts.materials,
      textures: this.counts.textures, skins: this.counts.skins, morphTargets: this.counts.morphTargets,
      animations: [...this.animations].sort(byName), lights: [...this.lights].sort(), cameras: [...this.cameras].sort(byName), extensionsUsed: [...this.used].sort(),
    };
  }
}
//#endregion 🧰️Kit

//#region 🎨️Models
function buildDemo(k: Kit) {
  const tiles = k.texture('tiles', png(128, (x, y) => (((x >> 4) + (y >> 4)) & 1 ? [214, 210, 200, 255] : [92, 108, 128, 255])));
  k.node('floor', undefined, { t: [0, -0.1, 0], mesh: k.mesh('Floor', boxGeo([0, 0, 0], [2.4, 0.1, 2.4]), k.material('Tiles', { baseTex: tiles, roughness: 0.85 })) });
  k.node('pedestal', undefined, { t: [0, 0.3, 0], mesh: k.mesh('Pedestal', cylinderGeo(0.85, 0.6, 48), k.material('Slate', { base: [0.16, 0.19, 0.24, 1], roughness: 0.55 })) });
  const ring = k.node('ring', undefined, { t: [0, 1.65, 0], r: qAxis([1, 0, 0], Math.PI / 2), mesh: k.mesh('Ring', torusGeo(0.8, 0.11), k.material('Gold', { base: [1, 0.77, 0.34, 1], metallic: 0.9, roughness: 0.28 })) });
  k.node('pearl', undefined, { t: [0, 1.65, 0], mesh: k.mesh('Pearl', sphereGeo(0.45, 40, 24), k.material('Lacquer', { base: [0.08, 0.42, 0.85, 1], roughness: 0.2, clearcoat: 1 })) });
  k.node('block', undefined, { t: [1.55, 0.35, 0.9], r: qAxis([0, 1, 0], 0.6), mesh: k.mesh('Block', boxGeo([0, 0, 0], [0.35, 0.35, 0.35]), k.material('Coral', { base: [0.92, 0.35, 0.27, 1], roughness: 0.5 })) });
  k.node('column', undefined, { t: [-1.55, 0.6, -0.9], mesh: k.mesh('Column', cylinderGeo(0.28, 1.2, 32), k.material('Sage', { base: [0.38, 0.66, 0.5, 1], roughness: 0.65 })) });
  k.node('lantern', undefined, { t: [-1.55, 1.45, -0.9], mesh: k.mesh('Lantern', sphereGeo(0.22, 24, 16), k.material('Glow', { base: [1, 0.93, 0.8, 1], emissive: [1, 0.8, 0.45], emissiveStrength: 2, roughness: 0.9 })) });
  const times = [0, 1, 2, 3, 4];
  k.animate('Turn', [{ node: ring, path: 'rotation', times, size: 4, values: times.flatMap((t) => new Quaternion().setFromAxisAngle(new Vector3(0, 1, 0), (TAU * t) / 4).multiply(new Quaternion().setFromAxisAngle(new Vector3(1, 0, 0), Math.PI / 2)).toArray()) }]);
}

function buildBalls(k: Kit) {
  const grad = k.texture('gradient', png(128, (x, y) => [x * 2, 255 - y * 2, 128, 255]));
  const checker = k.texture('checker', png(128, (x, y) => (((x >> 4) + (y >> 4)) & 1 ? [240, 240, 240, 255] : [30, 60, 160, 255])));
  const stripes = k.texture('stripes', png(128, (x, y) => ((y >> 3) & 1 ? [255, 200, 60, 255] : [60, 20, 0, 255])));
  const alpha = k.texture('alpha', png(128, (x, y) => [200, 120, 255, (((x >> 3) + (y >> 3)) & 1) ? 255 : 0]));
  const bump = k.texture('bump', png(128, normalPx));
  const specs: [string, MatSpec][] = [
    ['Metal', { base: [0.95, 0.75, 0.35, 1], metallic: 1, roughness: 0.25, baseTex: grad }],
    ['Rough', { roughness: 1, baseTex: checker }],
    ['Clearcoat', { base: [0.1, 0.3, 0.9, 1], roughness: 0.4, clearcoat: 1 }],
    ['Emissive', { base: [0.1, 0.1, 0.1, 1], roughness: 0.6, emissiveTex: stripes, emissive: [1, 0.4, 0.1], emissiveStrength: 3 }],
    ['AlphaMask', { baseTex: alpha, alphaMode: 'MASK', alphaCutoff: 0.5, doubleSided: true, roughness: 0.5 }],
    ['AlphaBlend', { base: [0.2, 0.9, 0.4, 0.5], alphaMode: 'BLEND', roughness: 0.3 }],
    ['TextureTransform', { baseTex: checker, transform: { offset: [0.25, 0.1], rotation: 0.5, scale: [2, 2] }, roughness: 0.5 }],
    ['NormalMap', { base: [0.8, 0.8, 0.85, 1], normalTex: bump, normalScale: 1, roughness: 0.35 }],
  ];
  const sphere = sphereGeo(0.8, 32, 20);
  specs.forEach(([name, spec], i) => k.node(`ball-${name}`, undefined, { t: [(i - 3.5) * 1.9, 0, 0], mesh: k.mesh(name, sphere, k.material(name, spec)) }));
}

function buildFigure(k: Kit) {
  const defs: [string, number, V3][] = [
    ['hips', -1, [0, 1.2, 0]], ['spine', 0, [0, 0.5, 0]], ['head', 1, [0, 0.55, 0]],
    ['arm-l', 1, [0.42, 0.42, 0]], ['forearm-l', 3, [0, -0.5, 0]], ['arm-r', 1, [-0.42, 0.42, 0]], ['forearm-r', 5, [0, -0.5, 0]],
    ['leg-l', 0, [0.2, -0.15, 0]], ['shin-l', 7, [0, -0.5, 0]], ['leg-r', 0, [-0.2, -0.15, 0]], ['shin-r', 9, [0, -0.5, 0]],
  ];
  const joints: any[] = [], world: V3[] = [], J: Record<string, any> = {};
  defs.forEach(([name, parent, t], i) => {
    const p = parent < 0 ? [0, 0, 0] : world[parent];
    world.push([p[0] + t[0], p[1] + t[1], p[2] + t[2]]);
    joints.push(k.node(name, parent < 0 ? undefined : joints[parent], { t }));
    J[name] = joints[i];
  });
  const parts: [number, V3, V3][] = [
    [0, [0, 0, 0], [0.28, 0.12, 0.14]], [1, [0, 0.2, 0], [0.26, 0.22, 0.14]], [2, [0, 0.08, 0], [0.16, 0.16, 0.16]],
    [3, [0, -0.21, 0], [0.07, 0.21, 0.07]], [4, [0, -0.23, 0], [0.06, 0.23, 0.06]],
    [5, [0, -0.21, 0], [0.07, 0.21, 0.07]], [6, [0, -0.23, 0], [0.06, 0.23, 0.06]],
    [7, [0, -0.25, 0], [0.09, 0.25, 0.09]], [8, [0, -0.25, 0], [0.08, 0.25, 0.08]], [8, [0, -0.5, 0.08], [0.08, 0.04, 0.16]],
    [9, [0, -0.25, 0], [0.09, 0.25, 0.09]], [10, [0, -0.25, 0], [0.08, 0.25, 0.08]], [10, [0, -0.5, 0.08], [0.08, 0.04, 0.16]],
  ];
  const body: Geo = { ...emptyGeo(), joints: [], weights: [] };
  for (const [j, off, half] of parts) {
    const c: V3 = [world[j][0] + off[0], world[j][1] + off[1], world[j][2] + off[2]];
    const g = boxGeo(c, half), base = body.position.length / 3;
    body.position.push(...g.position); body.normal.push(...g.normal); body.uv.push(...g.uv);
    body.index.push(...g.index.map((i) => i + base));
    for (let v = 0; v < g.position.length / 3; v++) { body.joints!.push(j, 0, 0, 0); body.weights!.push(1, 0, 0, 0); }
  }
  const inverseBind = world.map((w) => new Matrix4().makeTranslation(-w[0], -w[1], -w[2]).toArray());
  const skin = k.skin('figure-skin', joints, inverseBind);
  k.node('figure', undefined, { mesh: k.mesh('Figure', body, k.material('Suit', { base: [0.2, 0.5, 0.8, 1], roughness: 0.6 })), skin });
  const X: V3 = [1, 0, 0], Z: V3 = [0, 0, 1];
  const W = Array.from({ length: 9 }, (_, i) => i / 8), WV = Array.from({ length: 9 }, (_, i) => (i * 1.5) / 8);
  const ph = (t: number, period: number) => (TAU * t) / period;
  k.animate('Walk', [
    { node: J.hips, path: 'translation', times: W, size: 3, values: W.flatMap((t) => [0, 1.2 + 0.02 * Math.cos(2 * ph(t, 1)), 0]) },
    rot(J['leg-l'], W, X, (t) => 0.5 * Math.sin(ph(t, 1))),
    rot(J['leg-r'], W, X, (t) => -0.5 * Math.sin(ph(t, 1))),
    rot(J['shin-l'], W, X, (t) => (0.3 * (1 - Math.cos(ph(t, 1)))) / 2),
    rot(J['shin-r'], W, X, (t) => (0.3 * (1 + Math.cos(ph(t, 1)))) / 2),
    rot(J['arm-l'], W, X, (t) => -0.4 * Math.sin(ph(t, 1))),
    rot(J['arm-r'], W, X, (t) => 0.4 * Math.sin(ph(t, 1))),
  ]);
  k.animate('Wave', [
    rot(J['arm-r'], WV, Z, (t) => -2.2 + 0.1 * Math.sin(ph(t, 1.5))),
    rot(J['forearm-r'], WV, Z, (t) => 0.9 * Math.sin(2 * ph(t, 1.5))),
  ]);
}

function buildMorph(k: Kit) {
  const base = sphereGeo(0.8, 32, 24);
  const squash = base.position.map((v, i) => (i % 3 === 1 ? v * 0.6 : v * 1.25));
  const bulge = base.position.map((v, i) => v + base.normal[i] * 0.35);
  const mesh = k.mesh('Jelly', base, k.material('Jelly', { base: [0.3, 0.8, 0.6, 1], roughness: 0.3 }), [squash, bulge], ['Squash', 'Bulge']);
  const node = k.node('jelly', undefined, { mesh });
  const times = [0, 0.5, 1, 1.5, 2];
  k.animate('Breathe', [{ node, path: 'weights', times, size: 2, values: [0, 0, 1, 0, 0, 1, 1, 0, 0, 0] }]);
}

function buildLights(k: Kit) {
  const floor = k.mesh('Floor', boxGeo([0, 0, 0], [5, 0.05, 5]), k.material('Floor', { base: [0.7, 0.7, 0.72, 1], roughness: 0.8 }));
  k.node('floor', undefined, { t: [0, -0.05, 0], mesh: floor });
  k.node('gold-ball', undefined, { t: [-1, 0.5, 0], mesh: k.mesh('Ball', sphereGeo(0.5, 32, 20), k.material('Gold', { base: [1, 0.8, 0.3, 1], metallic: 1, roughness: 0.2 })) });
  k.node('blue-cube', undefined, { t: [1, 0.5, 0.5], mesh: k.mesh('Cube', boxGeo([0, 0, 0], [0.5, 0.5, 0.5]), k.material('Blue', { base: [0.2, 0.4, 0.9, 1], roughness: 0.6 })) });
  k.node('Sun', undefined, { t: [0, 4, 0], r: dirQuat([-0.4, -1, -0.3]), light: k.light('Sun', 'directional', { color: [1, 0.97, 0.9], intensity: 3 }) });
  k.node('Lamp', undefined, { t: [2, 2, 1.5], light: k.light('Lamp', 'point', { color: [1, 0.6, 0.3], intensity: 20, range: 10 }) });
  const spotPos: V3 = [-2, 3, 1.5];
  k.node('Spot', undefined, { t: spotPos, r: dirQuat([-spotPos[0], -spotPos[1], -spotPos[2]]), light: k.light('Spot', 'spot', { color: [0.9, 0.95, 1], intensity: 40, range: 12, inner: 0.3, outer: 0.6 }) });
  k.node('Front', undefined, { t: [0, 1.4, 6], camera: k.camera('Front', 'perspective', { yfov: 0.7, znear: 0.1, zfar: 100 }) });
  k.node('Top', undefined, { t: [0, 8, 0], r: dirQuat([0, -1, 0]), camera: k.camera('Top', 'orthographic', { xmag: 4, ymag: 4, znear: 0.1, zfar: 50 }) });
}

function buildRoom(k: Kit) {
  const wood = k.texture('wood', png(128, (x, y) => (((y >> 4) & 1) ? [150 + (x % 16) * 2, 95, 50, 255] : [128, 80 + (x % 8) * 2, 40, 255])));
  const rugTex = k.texture('rug', png(128, (x, y) => (((x >> 4) + (y >> 4)) & 1 ? [170, 40, 40, 255] : [230, 210, 180, 255])));
  const wall = k.material('Wall', { base: [0.92, 0.9, 0.85, 1], roughness: 0.9 });
  const woodMat = k.material('Wood', { baseTex: wood, roughness: 0.6 });
  const fabric = k.material('Fabric', { base: [0.25, 0.4, 0.55, 1], roughness: 1 });
  const metal = k.material('Metal', { base: [0.6, 0.6, 0.62, 1], metallic: 1, roughness: 0.35 });
  const shade = k.material('Shade', { base: [1, 0.95, 0.85, 1], emissive: [1, 0.85, 0.6], emissiveStrength: 2, roughness: 0.9 });
  const rug = k.material('Rug', { baseTex: rugTex, roughness: 1 });
  const box = (parent: any, name: string, t: V3, h: V3, mat: any) => k.node(name, parent, { t, mesh: k.mesh(name, boxGeo([0, 0, 0], h), mat) });
  const room = k.node('room');
  const structure = k.node('structure', room);
  box(structure, 'floor', [0, -0.05, 0], [3, 0.05, 2], woodMat);
  box(structure, 'wall-north', [0, 1.5, -2], [3, 1.5, 0.05], wall);
  box(structure, 'wall-south', [0, 1.5, 2], [3, 1.5, 0.05], wall);
  box(structure, 'wall-west', [-3, 1.5, 0], [0.05, 1.5, 2], wall);
  box(structure, 'wall-east', [3, 1.5, 0], [0.05, 1.5, 2], wall);
  const furniture = k.node('furniture', room);
  box(furniture, 'rug', [0.2, 0.005, 0.2], [1.2, 0.005, 0.8], rug);
  const table = k.node('table', furniture, { t: [0.6, 0, 0] });
  box(table, 'table-top', [0, 0.75, 0], [0.6, 0.03, 0.4], woodMat);
  [[-0.55, -0.35], [0.55, -0.35], [-0.55, 0.35], [0.55, 0.35]].forEach(([x, z], i) => box(table, `table-leg-${i}`, [x, 0.37, z], [0.03, 0.37, 0.03], metal));
  for (const [i, z] of [[0, -0.9], [1, 0.9]] as [number, number][]) {
    const chair = k.node(`chair-${i}`, furniture, { t: [0.6, 0, z] });
    box(chair, 'seat', [0, 0.45, 0], [0.22, 0.02, 0.22], woodMat);
    box(chair, 'back', [0, 0.7, -0.2], [0.22, 0.25, 0.02], woodMat);
    [[-0.2, -0.2], [0.2, -0.2], [-0.2, 0.2], [0.2, 0.2]].forEach(([x, zz], j) => box(chair, `leg-${j}`, [x, 0.22, zz], [0.02, 0.22, 0.02], metal));
  }
  const sofa = k.node('sofa', furniture, { t: [-1.8, 0, -1.2] });
  box(sofa, 'sofa-base', [0, 0.3, 0], [1, 0.25, 0.45], fabric);
  box(sofa, 'sofa-back', [0, 0.7, -0.38], [1, 0.25, 0.07], fabric);
  box(sofa, 'sofa-arm-left', [-1.07, 0.5, 0], [0.07, 0.2, 0.45], fabric);
  box(sofa, 'sofa-arm-right', [1.07, 0.5, 0], [0.07, 0.2, 0.45], fabric);
  const lamp = k.node('lamp', furniture, { t: [-2.2, 0, 1.2] });
  box(lamp, 'lamp-base', [0, 0.03, 0], [0.18, 0.03, 0.18], metal);
  box(lamp, 'lamp-pole', [0, 0.7, 0], [0.02, 0.7, 0.02], metal);
  box(lamp, 'lamp-shade', [0, 1.45, 0], [0.2, 0.2, 0.2], shade);
}
//#endregion 🎨️Models

const MODELS = [
  { id: 'demo', folder: '🎬️demo', en: 'Demo', de: 'Demo', build: buildDemo },
  { id: 'material-balls', folder: '⚪️material-balls', en: 'Material balls', de: 'Materialkugeln', build: buildBalls },
  { id: 'figure-skin', folder: '🦴️figure-skin', en: 'Articulated figure', de: 'Gelenkfigur', build: buildFigure },
  { id: 'morph-weight', folder: '🫧️morph-weight', en: 'Morph weight', de: 'Morph-Gewicht', build: buildMorph },
  { id: 'lights-cameras', folder: '💡️lights-cameras', en: 'Lights and cameras', de: 'Lichter und Kameras', build: buildLights },
  { id: 'furnished-room', folder: '🛋️furnished-room', en: 'Furnished room', de: 'Möbliertes Zimmer', build: buildRoom },
];

//#region ✅️Validation: gltf-transform, three.js GLTFLoader, Khronos gltf-validator
function installBrowserShims() {
  const g = globalThis as any;
  if (!g.createImageBitmap) {
    g.createImageBitmap = async (blob: Blob) => {
      const b = new Uint8Array(await blob.arrayBuffer());
      const dv = new DataView(b.buffer, b.byteOffset, b.byteLength);
      return { width: dv.getUint32(16), height: dv.getUint32(20), close() {} };
    };
  }
}
async function gltfTransformFacts(io: NodeIO, bytes: Uint8Array): Promise<Facts> {
  const root = (await io.readBinary(bytes)).getRoot();
  const prims = root.listMeshes().flatMap((m) => m.listPrimitives());
  return {
    nodes: root.listNodes().length, meshes: root.listMeshes().length, primitives: prims.length, materials: root.listMaterials().length,
    textures: root.listTextures().length, skins: root.listSkins().length, morphTargets: prims.reduce((s, p) => s + p.listTargets().length, 0),
    animations: root.listAnimations().map((a) => ({ name: a.getName(), channels: a.listChannels().length })).sort(byName),
    lights: root.listNodes().map((n) => n.getExtension<any>('KHR_lights_punctual')).filter(Boolean).map((l) => l.getType()).sort(),
    cameras: root.listCameras().map((c) => ({ name: c.getName(), type: c.getType() })).sort(byName),
    extensionsUsed: root.listExtensionsUsed().map((e) => e.extensionName).sort(),
  };
}
async function threeFacts(bytes: Uint8Array): Promise<{ facts: Facts; sceneMeshes: number }> {
  installBrowserShims();
  const gltf: any = await new Promise((resolve, reject) => new GLTFLoader().parse(bytes.slice().buffer, '', resolve, reject));
  const json = gltf.parser.json;
  const objects: any[] = [];
  gltf.scene.traverse((o: any) => objects.push(o));
  const prims: any[] = json.meshes.flatMap((m: any) => m.primitives);
  const kind = (o: any) => (o.isDirectionalLight ? 'directional' : o.isPointLight ? 'point' : o.isSpotLight ? 'spot' : 'other');
  return {
    facts: {
      nodes: json.nodes.length, meshes: json.meshes.length, primitives: prims.length, materials: (json.materials ?? []).length,
      textures: (json.textures ?? []).length, skins: (json.skins ?? []).length, morphTargets: prims.reduce((s, p) => s + (p.targets?.length ?? 0), 0),
      animations: gltf.animations.map((a: any) => ({ name: a.name, channels: a.tracks.length })).sort(byName),
      lights: objects.filter((o) => o.isLight).map(kind).sort(),
      cameras: (json.cameras ?? []).map((c: any) => ({ name: c.name, type: c.type })).sort(byName),
      extensionsUsed: [...(json.extensionsUsed ?? [])].sort(),
    },
    sceneMeshes: objects.filter((o) => o.isMesh).length,
  };
}
async function validate(io: NodeIO, bytes: Uint8Array, expected: Facts): Promise<{ problems: string[]; lines: string[] }> {
  const problems: string[] = [], lines: string[] = [];
  const compare = (lib: string, facts: Facts) => {
    for (const key of Object.keys(expected)) if (key !== 'id' && JSON.stringify(facts[key]) !== JSON.stringify(expected[key])) problems.push(`${lib}.${key}: ${JSON.stringify(facts[key])} != expected ${JSON.stringify(expected[key])}`);
    lines.push(`  ${lib}: ${JSON.stringify(facts)}`);
  };
  compare('gltf-transform', await gltfTransformFacts(io, bytes));
  const three = await threeFacts(bytes);
  compare('three.js GLTFLoader', three.facts);
  if (three.sceneMeshes !== expected.primitives) problems.push(`three.scene meshes ${three.sceneMeshes} != primitives ${expected.primitives}`);
  const report = await gltfValidator.validateBytes(bytes);
  lines.push(`  gltf-validator: errors=${report.issues.numErrors} warnings=${report.issues.numWarnings}`);
  if (report.issues.numErrors > 0) problems.push(`gltf-validator: ${report.issues.numErrors} errors`);
  return { problems, lines };
}
//#endregion ✅️Validation

//#region 🦀️Rust and TypeScript declarations per example folder
const rustDeclaration = (m: (typeof MODELS)[number]) => `//! 📚️ Example \`${m.id}\` for stdio.gltf: a generated glTF 2.0 binary (\`🖼️assets/🧊️${m.id}.glb\`), produced by the ticket generator and accepted by three.js, @gltf-transform/core and gltf-validator.

use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

/// 🏷️ Stable example id for the navbar picker / \`setActiveExample\`.
pub const ID: &str = "${m.id}";

/// 🗣️ Localized picker label.
pub fn label() -> LocalizedLabel {
    LocalizedLabel::native("${m.en}", "${m.de}")
}

/// 🖼️ Icon id.
pub const ICON: &str = "cube";

/// 🧊️ The generated \`.glb\` bytes, embedded at build time.
pub const BYTES: &[u8] = include_bytes!("🖼️assets/🧊️${m.id}.glb");

/// 🧬️ Decodes [\`BYTES\`] through the real \`.glb\` container codec.
pub fn decoded_snapshot() -> semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot {
    semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::decode_glb(BYTES).unwrap_or_else(|error| panic!("{ID} example decodes: {error}"))
}

/// 📄️ Full-fidelity JSON serialization of the decoded snapshot, produced on demand.
fn document_json() -> String {
    semio_framework_pack_json::to_json_string(&decoded_snapshot())
}

/// 📚️ Canonical example source for \`App::example_source\`, deferred until something asks for the document.
pub fn source() -> ExampleSource {
    ExampleSource::deferred(ID, label(), ICON, ".glb", BYTES, document_json)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
`;

const rustTests = (m: (typeof MODELS)[number]) => `use super::*;

#[semio_framework_async_macros::async_test]
async fn bytes_are_a_glb_container_within_budget() {
    assert_eq!(&BYTES[..4], b"glTF");
    assert!(BYTES.len() < 300 * 1024);
}

#[semio_framework_async_macros::async_test]
async fn base_model_decodes_to_a_gltf_2_document() {
    assert_eq!(decoded_snapshot().document.asset.version, "2.0");
}

#[semio_framework_async_macros::async_test]
async fn source_declares_its_id() {
    assert_eq!(source().id(), ID);
    assert!(!source().document_json().is_empty());
}
`;

function writeDeclarations(m: (typeof MODELS)[number]) {
  const dir = `${EXAMPLES}/${m.folder}`;
  mkdirSync(`${dir}/🧪️tests/🔬️unit`, { recursive: true });
  writeFileSync(`${dir}/🦀️.rs`, rustDeclaration(m));
  writeFileSync(`${dir}/🧪️tests/🔬️unit/🦀️.rs`, rustTests(m));
  writeFileSync(`${dir}/🟦️.ts`, `/** 🧊️ ${m.id} gltf */\nexport const ID = '${m.id}';\n`);
}
//#endregion 🦀️Rust and TypeScript declarations

async function main() {
  const io = new NodeIO().registerExtensions(EXTENSIONS);
  mkdirSync(GENERATED, { recursive: true });
  const lines: string[] = [];
  const accepted: (typeof MODELS)[number][] = [];
  let failures = 0;
  const wanted = process.argv.slice(2);
  const selected = MODELS.filter((m) => !wanted.length || wanted.includes(m.id));
  for (const m of selected) {
    const kit = new Kit();
    m.build(kit);
    const expected = kit.facts(m.id);
    const bytes = await io.writeBinary(kit.doc);
    lines.push(`== ${m.id}: ${bytes.byteLength} bytes`);
    if (bytes.byteLength > BUDGET) { lines.push(`  FAIL size budget ${BUDGET}`); failures++; continue; }
    const result = await validate(io, bytes, expected);
    lines.push(...result.lines);
    if (result.problems.length) { lines.push(...result.problems.map((p) => `  FAIL ${p}`)); failures++; continue; }
    lines.push('  PASS');
    const dir = `${EXAMPLES}/${m.folder}`;
    mkdirSync(`${dir}/🖼️assets`, { recursive: true });
    writeFileSync(`${dir}/🖼️assets/🧊️${m.id}.glb`, bytes);
    writeFileSync(`${dir}/🖼️assets/🧊️${m.id}.expected.json`, `${JSON.stringify(expected, null, 2)}\n`);
    writeDeclarations(m);
    accepted.push(m);
  }
  writeFileSync(`${GENERATED}/validation.txt`, `${lines.join('\n')}\n`);
  console.log(lines.join('\n'));
  console.log(`accepted ${accepted.length} of ${selected.length}, failures ${failures}`);
  if (failures) process.exit(1);
}

await main();
