#!/usr/bin/env repo
/** 🧫️ Writes the Draco fixtures. Streams come from the draco3d encoder and every expected value from the draco3d decoder;
 * the ticket-local twin `prototype.mjs` is checked against the same values. */
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import draco3d from "draco3d";
import { decode } from "./prototype.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, "../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🐉️draco/🧪️tests/🧫️fixtures");
mkdirSync(out, { recursive: true });
const encoderModule: any = await draco3d.createEncoderModule({});
const decoderModule: any = await draco3d.createDecoderModule({});

let state = 11;
const random = () => (state = (state * 48271) % 2147483647) / 2147483647;

type Attribute = { kind: "POSITION" | "NORMAL" | "COLOR" | "TEX_COORD" | "GENERIC"; type: "Float" | "UInt8" | "UInt16" | "Int16" | "Int8" | "UInt32" | "Int32"; components: number; values: number[] };
type Mesh = { faces: number[]; points: number; attributes: Attribute[] };

const float = (kind: Attribute["kind"], components: number, values: number[]): Attribute => ({ kind, type: "Float", components, values });
const unit = (x: number, y: number, z: number) => { const l = Math.hypot(x, y, z) || 1; return [x / l, y / l, z / l]; };

/** 🏁️ A wavy grid, optionally with cut out cells (boundaries and holes). */
function grid(n: number, hole: (x: number, y: number) => boolean): Mesh {
  const positions: number[] = [], normals: number[] = [], uvs: number[] = [], faces: number[] = [];
  for (let y = 0; y <= n; y++) for (let x = 0; x <= n; x++) {
    positions.push(x / n, y / n, 0.2 * Math.sin(x * 0.7) * Math.cos(y * 0.9));
    normals.push(...unit(-0.14 * Math.cos(x * 0.7) * Math.cos(y * 0.9), 0.18 * Math.sin(x * 0.7) * Math.sin(y * 0.9), 1));
    uvs.push(x / n + 0.01 * random(), y / n);
  }
  for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) {
    if (hole(x, y)) continue;
    const a = y * (n + 1) + x;
    faces.push(a, a + 1, a + n + 1, a + n + 1, a + 1, a + n + 2);
  }
  return compact({ faces, points: (n + 1) * (n + 1), attributes: [float("POSITION", 3, positions), float("NORMAL", 3, normals), float("TEX_COORD", 2, uvs)] });
}

/** 🍩️ A torus: one handle, with a texture seam along both circles. */
function torus(u: number, v: number): Mesh {
  const positions: number[] = [], normals: number[] = [], uvs: number[] = [], faces: number[] = [];
  for (let i = 0; i <= u; i++) for (let j = 0; j <= v; j++) {
    const a = ((i % u) / u) * Math.PI * 2, b = ((j % v) / v) * Math.PI * 2;
    positions.push((1 + 0.3 * Math.cos(b)) * Math.cos(a), (1 + 0.3 * Math.cos(b)) * Math.sin(a), 0.3 * Math.sin(b));
    normals.push(...unit(Math.cos(b) * Math.cos(a), Math.cos(b) * Math.sin(a), Math.sin(b)));
    uvs.push(i / u, j / v);
  }
  for (let i = 0; i < u; i++) for (let j = 0; j < v; j++) {
    const a = i * (v + 1) + j, b = a + v + 1;
    faces.push(a, b, a + 1, a + 1, b, b + 1);
  }
  return { faces, points: (u + 1) * (v + 1), attributes: [float("POSITION", 3, positions), float("NORMAL", 3, normals), float("TEX_COORD", 2, uvs)] };
}

/** 🎲️ A subdivided cube with flat normals and one texture chart per side: seams on every edge. */
function cube(n: number): Mesh {
  const positions: number[] = [], normals: number[] = [], uvs: number[] = [], faces: number[] = [];
  const sides = [[0, 1, 2, 1], [1, 2, 0, 1], [2, 0, 1, 1], [1, 0, 2, -1], [2, 1, 0, -1], [0, 2, 1, -1]];
  sides.forEach(([a, b, c, sign]) => {
    const base = positions.length / 3;
    for (let y = 0; y <= n; y++) for (let x = 0; x <= n; x++) {
      const p = [0, 0, 0], q = [0, 0, 0];
      p[a] = x / n; p[b] = y / n; p[c] = sign > 0 ? 1 : 0; q[c] = sign;
      positions.push(...p); normals.push(...q); uvs.push(x / n, y / n);
    }
    for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) {
      const i = base + y * (n + 1) + x;
      faces.push(i, i + 1, i + n + 1, i + n + 1, i + 1, i + n + 2);
    }
  });
  return { faces, points: positions.length / 3, attributes: [float("POSITION", 3, positions), float("NORMAL", 3, normals), float("TEX_COORD", 2, uvs)] };
}

/** 🦴️ Two separate patches with byte colours, joints, weights and signed extras. */
function skinned(n: number): Mesh {
  const base = grid(n, () => false);
  const second = grid(3, (x, y) => x === 1 && y === 1);
  const faces = [...base.faces, ...second.faces.map((index) => index + base.points)];
  const points = base.points + second.points;
  const positions = [...base.attributes[0].values, ...second.attributes[0].values.map((value, at) => value + (at % 3 === 0 ? 2 : 0))];
  const colors: number[] = [], joints: number[] = [], weights: number[] = [], signed: number[] = [], wide: number[] = [];
  for (let p = 0; p < points; p++) {
    colors.push((p * 7) & 255, (p * 13) & 255, 200, 255);
    joints.push(p % 19, (p % 19) + 1, 300, 0);
    weights.push(0.5, 0.25, 0.25, 0);
    signed.push((p % 40) - 20, -p);
    wide.push(p * 100003);
  }
  return { faces, points, attributes: [float("POSITION", 3, positions), { kind: "COLOR", type: "UInt8", components: 4, values: colors }, { kind: "GENERIC", type: "UInt16", components: 4, values: joints }, float("GENERIC", 4, weights), { kind: "GENERIC", type: "Int16", components: 2, values: signed }, { kind: "GENERIC", type: "UInt32", components: 1, values: wide }] };
}

/** 🥣️ Random triangles over few points: non-manifold edges and vertices. */
function soup(points: number, triangles: number): Mesh {
  const positions = Array.from({ length: points * 3 }, () => random());
  const faces: number[] = [];
  while (faces.length < triangles * 3) {
    const t = [0, 1, 2].map(() => Math.floor(random() * points));
    if (new Set(t).size === 3) faces.push(...t);
  }
  return compact({ faces, points, attributes: [float("POSITION", 3, positions)] });
}

/** 🌐️ A closed sphere whose normals cover every octant; inwards normals oppose the geometry. Texture coordinates repeat
 * and positions coincide at the poles. */
function sphere(u: number, v: number, sign: number): Mesh {
  const positions: number[] = [], normals: number[] = [], uvs: number[] = [], bytes: number[] = [], words: number[] = [], faces: number[] = [];
  for (let i = 0; i <= u; i++) for (let j = 0; j <= v; j++) {
    const a = ((i % u) / u) * Math.PI * 2, b = (j / v) * Math.PI;
    const n = [Math.sin(b) * Math.cos(a), Math.sin(b) * Math.sin(a), Math.cos(b)].map((value) => (Math.abs(value) < 1e-9 ? 0 : value));
    positions.push(...n); normals.push(...n.map((value) => value * sign)); uvs.push(Math.floor(i / 2) / u, Math.floor(j / 2) / v);
    bytes.push(((i * 17 + j) % 255) - 127); words.push((i - j) * 1000000);
  }
  for (let i = 0; i < u; i++) for (let j = 0; j < v; j++) {
    const a = i * (v + 1) + j, b = a + v + 1;
    faces.push(a, a + 1, b, a + 1, b + 1, b);
  }
  return { faces, points: (u + 1) * (v + 1), attributes: [float("POSITION", 3, positions), float("NORMAL", 3, normals), float("TEX_COORD", 2, uvs), { kind: "GENERIC", type: "Int8", components: 1, values: bytes }, { kind: "GENERIC", type: "Int32", components: 1, values: words }] };
}

function compact(mesh: Mesh): Mesh {
  const used = [...new Set(mesh.faces)].sort((a, b) => a - b);
  const map = new Map(used.map((old, at) => [old, at]));
  return { faces: mesh.faces.map((index) => map.get(index)!), points: used.length, attributes: mesh.attributes.map((a) => ({ ...a, values: used.flatMap((old) => a.values.slice(old * a.components, (old + 1) * a.components)) })) };
}

type Options = { method: "edgebreaker" | "sequential"; speed: number; quantization?: Partial<Record<Attribute["kind"], number>>; metadata?: boolean };

function encode(mesh: Mesh, options: Options): { bytes: Uint8Array; ids: number[] } {
  const builder = new encoderModule.MeshBuilder();
  const source = new encoderModule.Mesh();
  builder.AddFacesToMesh(source, mesh.faces.length / 3, new Uint32Array(mesh.faces));
  const ids = mesh.attributes.map((a) => {
    const arrays: any = { Float: Float32Array, UInt8: Uint8Array, UInt16: Uint16Array, Int16: Int16Array, Int8: Int8Array, UInt32: Uint32Array, Int32: Int32Array };
    return builder[`Add${a.type}Attribute`](source, encoderModule[a.kind], mesh.points, a.components, new arrays[a.type](a.values));
  });
  if (options.metadata) {
    const metadataBuilder = new encoderModule.MetadataBuilder();
    const metadata = new encoderModule.Metadata();
    metadataBuilder.AddStringEntry(metadata, "name", "semio");
    metadataBuilder.AddIntEntry(metadata, "count", 3);
    builder.AddMetadata(source, metadata);
    const perAttribute = new encoderModule.Metadata();
    metadataBuilder.AddStringEntry(perAttribute, "name", "position");
    builder.SetMetadataForAttribute(source, ids[0], perAttribute);
  }
  const encoder = new encoderModule.Encoder();
  encoder.SetEncodingMethod(options.method === "edgebreaker" ? encoderModule.MESH_EDGEBREAKER_ENCODING : encoderModule.MESH_SEQUENTIAL_ENCODING);
  encoder.SetSpeedOptions(options.speed, options.speed);
  for (const [kind, bits] of Object.entries(options.quantization ?? {})) encoder.SetAttributeQuantization(encoderModule[kind], bits);
  const buffer = new encoderModule.DracoInt8Array();
  const length = encoder.EncodeMeshToDracoBuffer(source, buffer);
  if (length <= 0) throw new Error("encoding failed");
  const bytes = new Uint8Array(length);
  for (let at = 0; at < length; at++) bytes[at] = buffer.GetValue(at) & 255;
  for (const object of [buffer, encoder, source, builder]) encoderModule.destroy(object);
  return { bytes, ids };
}

function reference(bytes: Uint8Array, ids: number[]) {
  const decoder = new decoderModule.Decoder();
  const buffer = new decoderModule.DecoderBuffer();
  buffer.Init(new Int8Array(bytes.buffer, bytes.byteOffset, bytes.length), bytes.length);
  const mesh = new decoderModule.Mesh();
  const status = decoder.DecodeBufferToMesh(buffer, mesh);
  if (!status.ok()) throw new Error(status.error_msg());
  const faces = mesh.num_faces(), points = mesh.num_points();
  const indices: number[] = [];
  const face = new decoderModule.DracoInt32Array();
  for (let f = 0; f < faces; f++) { decoder.GetFaceFromMesh(mesh, f, face); indices.push(face.GetValue(0), face.GetValue(1), face.GetValue(2)); }
  const types: Record<number, [string, any, number]> = { 1: ["DT_INT8", Int8Array, 5120], 2: ["DT_UINT8", Uint8Array, 5121], 3: ["DT_INT16", Int16Array, 5122], 4: ["DT_UINT16", Uint16Array, 5123], 5: ["DT_INT32", Int32Array, 5124], 6: ["DT_UINT32", Uint32Array, 5125], 9: ["DT_FLOAT32", Float32Array, 5126] };
  const attributes = ids.map((id) => {
    const attribute = decoder.GetAttributeByUniqueId(mesh, id);
    const [name, array, componentType] = types[attribute.data_type()];
    const length = points * attribute.num_components();
    const size = length * array.BYTES_PER_ELEMENT;
    const pointer = decoderModule._malloc(size);
    decoder.GetAttributeDataArrayForAllPoints(mesh, attribute, decoderModule[name], size, pointer);
    const values = new array(new array(decoderModule.HEAPF32.buffer, pointer, length));
    decoderModule._free(pointer);
    return { id, componentType, components: attribute.num_components(), values };
  });
  return { indices, points, attributes };
}

/** #️⃣ FNV-1a over little-endian bytes. */
function fnv(bytes: Uint8Array): string {
  let hash = 0xcbf29ce484222325n;
  for (const byte of bytes) hash = BigInt.asUintN(64, (hash ^ BigInt(byte)) * 0x100000001b3n);
  return hash.toString(16).padStart(16, "0");
}
const raw = (view: ArrayBufferView) => new Uint8Array(view.buffer, view.byteOffset, view.byteLength);
const pack = (view: ArrayBufferView, full: boolean) => (full ? { base64: Buffer.from(raw(view)).toString("base64") } : { fnv1a: fnv(raw(view)) });

const quantized = { POSITION: 11, NORMAL: 8, TEX_COORD: 10 } as const;
const coarse = { POSITION: 7, NORMAL: 4, TEX_COORD: 6 } as const;
const fine = { POSITION: 20, NORMAL: 14, TEX_COORD: 16 } as const;
const meshes: [string, Mesh][] = [
  ["triangle", { faces: [0, 1, 2], points: 3, attributes: [float("POSITION", 3, [0, 0, 0, 1, 0, 0, 0, 1, 0])] }],
  ["plane", grid(6, () => false)],
  ["holes", grid(9, (x, y) => (x === 2 && y === 2) || (x >= 5 && x <= 6 && y >= 4 && y <= 6))],
  ["torus", torus(12, 7)],
  ["cube", cube(3)],
  ["skinned", skinned(5)],
  ["soup", soup(30, 70)],
  ["sphere", sphere(8, 5, 1)],
  ["inside-out", sphere(8, 5, -1)],
  ["large-holes", grid(26, (x, y) => x % 7 === 3 && y % 5 === 2)],
  ["large-torus", torus(40, 20)],
  ["large-cube", cube(11)],
  ["large-soup", soup(500, 1100)],
  ["large-sphere", sphere(36, 18, -1)],
];
const plans: [string, Options][] = [
  ["edgebreaker-0", { method: "edgebreaker", speed: 0, quantization: quantized }],
  ["edgebreaker-1", { method: "edgebreaker", speed: 1, quantization: fine }],
  ["edgebreaker-3", { method: "edgebreaker", speed: 3, quantization: quantized }],
  ["edgebreaker-5", { method: "edgebreaker", speed: 5, quantization: coarse }],
  ["edgebreaker-10", { method: "edgebreaker", speed: 10, quantization: quantized }],
  ["edgebreaker-float", { method: "edgebreaker", speed: 3 }],
  ["sequential-0", { method: "sequential", speed: 0, quantization: quantized }],
  ["sequential-10", { method: "sequential", speed: 10, quantization: coarse }],
  ["sequential-float", { method: "sequential", speed: 5 }],
];

const cases: unknown[] = [];
const failures: string[] = [];
let checked = 0;
for (const [meshName, mesh] of meshes) {
  for (const [planName, plan] of plans) {
    const name = `${meshName}-${planName}`;
    const options = { ...plan, metadata: meshName === "torus" };
    const { bytes, ids } = encode(mesh, options);
    const expected = reference(bytes, ids);
    checked++;
    try {
      const actual = decode(bytes);
      if (actual.consumed !== bytes.length) throw new Error(`consumed ${actual.consumed} of ${bytes.length}`);
      if (actual.points !== expected.points) throw new Error(`points ${actual.points} != ${expected.points}`);
      if (actual.indices.join() !== expected.indices.join()) throw new Error("indices differ");
      for (const want of expected.attributes) {
        const got = actual.attributes.find((a: any) => a.id === want.id);
        if (!got) throw new Error(`attribute ${want.id} missing`);
        const at = Array.from(want.values as ArrayLike<number>).findIndex((value, k) => !Object.is(value, got.values[k]) && value !== got.values[k]);
        if (at >= 0 || got.values.length !== want.values.length) throw new Error(`attribute ${want.id} differs at ${at}: ${got.values[at]} != ${(want.values as any)[at]}`);
      }
    } catch (error) {
      failures.push(`${name}: ${(error as Error).message}`);
    }
    const large = meshName.startsWith("large");
    const kept = large ? ["edgebreaker-0", "edgebreaker-3", "edgebreaker-10", "sequential-0"].includes(planName) : meshName !== "soup" || planName.startsWith("edgebreaker");
    if (!kept) continue;
    const full = expected.indices.length <= 120;
    cases.push({
      name,
      draco: Buffer.from(bytes).toString("base64"),
      triangles: expected.indices.length / 3,
      points: expected.points,
      indices: pack(new Uint32Array(expected.indices), full),
      attributes: expected.attributes.map((a, at) => ({ semantic: `_A${at}`, id: a.id, componentType: a.componentType, components: a.components, ...pack(a.values, full) })),
    });
  }
}
/** 🧮️ A minimal rANS symbol block of the raw scheme, for stream features the draco3d encoder offers no option for. */
function symbolBlock(symbols: number[]): number[] {
  const count = Math.max(...symbols) + 1, precision = 4096, base = precision * 4;
  const frequency = Array.from({ length: count }, (_, symbol) => symbols.filter((value) => value === symbol).length);
  const probability = frequency.map((f) => (f ? Math.max(1, Math.floor((f * precision) / symbols.length)) : 0));
  probability[probability.indexOf(Math.max(...probability))] += precision - probability.reduce((sum, value) => sum + value, 0);
  const cumulative = probability.map((_, at) => probability.slice(0, at).reduce((sum, value) => sum + value, 0));
  const data: number[] = [];
  let state = base;
  for (const symbol of [...symbols].reverse()) {
    while (state >= (base / precision) * 256 * probability[symbol]) { data.push(state % 256); state = Math.floor(state / 256); }
    state = Math.floor(state / probability[symbol]) * precision + (state % probability[symbol]) + cumulative[symbol];
  }
  const rest = state - base, extra = rest < 1 << 6 ? 0 : rest < 1 << 14 ? 1 : rest < 1 << 22 ? 2 : 3;
  const packed = rest + extra * 2 ** (8 * (extra + 1) - 2);
  for (let at = 0; at <= extra; at++) data.push(Math.floor(packed / 2 ** (8 * at)) & 255);
  const table = probability.flatMap((p) => (p === 0 ? [3] : p < 64 ? [p << 2] : [((p & 63) << 2) | 1, p >> 6]));
  return [1, 4, count, ...table, data.length, ...data];
}

/** 🪡️ A hand-written sequential stream: nested metadata, compressed indices and values that are not entropy coded. */
function crafted(): { bytes: Uint8Array; ids: number[] } {
  const text = (value: string) => [...Buffer.from(value)];
  const indices = [0, 1, 2, 2, 1, 3];
  let last = 0;
  const differences = indices.map((index) => { const d = index - last; last = index; return (Math.abs(d) << 1) | (d < 0 ? 1 : 0); });
  const floats = [...new Uint8Array(new Float32Array([0, 0, 0, 1, 0, 0, 0, 1, 0, 1, 1, 0]).buffer)];
  const signed = [-3, 7, -300, 1200].flatMap((value) => { const symbol = value >= 0 ? value * 2 : -value * 2 - 1; return [symbol & 255, symbol >> 8]; });
  const bytes = [
    ...text("DRACO"), 2, 2, 1, 0, 0, 128,
    0, 1, 1, ...text("a"), 2, 7, 7, 1, 1, ...text("s"), 0, 0,
    2, 4, 0, ...symbolBlock(differences),
    1,
    2, 0, 9, 3, 0, 0, 4, 3, 1, 0, 1,
    0, 1,
    ...floats,
    254, 0, 2, ...signed,
  ];
  return { bytes: new Uint8Array(bytes), ids: [0, 1] };
}

{
  const { bytes, ids } = crafted();
  const expected = reference(bytes, ids);
  const actual = decode(bytes);
  if (actual.indices.join() !== expected.indices.join()) failures.push("crafted: indices differ");
  for (const want of expected.attributes) if (actual.attributes.find((a: any) => a.id === want.id)?.values.join() !== Array.from(want.values as ArrayLike<number>).join()) failures.push(`crafted: attribute ${want.id} differs`);
  checked++;
  cases.push({ name: "crafted-sequential", draco: Buffer.from(bytes).toString("base64"), triangles: expected.indices.length / 3, points: expected.points, indices: pack(new Uint32Array(expected.indices), true), attributes: expected.attributes.map((a, at) => ({ semantic: `_A${at}`, id: a.id, componentType: a.componentType, components: a.components, ...pack(a.values, true) })) });
}

/** 🎨️ One coloured quad with its colours stored as bytes and as floats, both to be read through a normalized
 * `UNSIGNED_BYTE` accessor: only the first stream matches it, the second has to be refused. */
const colours = [255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 128, 51, 102, 153, 204];
const typed = (["UInt8", "Float"] as const).map((type) => {
  const quad: Mesh = { faces: [0, 1, 2, 2, 1, 3], points: 4, attributes: [float("POSITION", 3, [0, 0, 0, 1, 0, 0, 0, 1, 0, 1, 1, 0]), { kind: "COLOR", type, components: 4, values: type === "Float" ? colours.map((value) => value / 255) : colours }] };
  const { bytes, ids } = encode(quad, { method: "sequential", speed: 5 });
  const expected = reference(bytes, ids);
  const colour = expected.attributes[1];
  return { name: type, draco: Buffer.from(bytes).toString("base64"), points: expected.points, corners: expected.indices.length, ids, refused: colour.componentType !== 5121, colours: type === "UInt8" ? Array.from(colour.values as ArrayLike<number>, (value) => Math.fround(value / 255)) : [] };
});
writeFileSync(join(out, "types.json"), JSON.stringify({ accessor: { componentType: 5121, normalized: true, type: "VEC4" }, cases: typed }, null, 1) + "\n");

writeFileSync(join(out, "draco.json"), JSON.stringify({ cases }, null, 1) + "\n");
console.log(`checked ${checked}, written ${cases.length}, failed ${failures.length}`);
for (const failure of failures.slice(0, 40)) console.log(failure);
