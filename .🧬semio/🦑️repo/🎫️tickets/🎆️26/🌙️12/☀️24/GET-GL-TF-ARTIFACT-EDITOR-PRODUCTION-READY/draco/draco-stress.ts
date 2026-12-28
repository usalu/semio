#!/usr/bin/env repo
/** 🏋️ Size and shape limits: the twin against the draco3d decoder. Writes `sizes.json`: rebuildable hand-written streams
 * around the index width limits (read by the Rust tests) and the parameters and digests of the encoder-made cases.
 * Without arguments it runs every batch in a process of its own, so that no memory piles up:
 * `repo capacity run --memory=1024 -- repo <path>`. */
import { spawnSync } from "node:child_process";
import { writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import draco3d from "draco3d";
import { decode } from "./prototype.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, "../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🐉️draco/🧪️tests/🧫️fixtures");
const encoderModule: any = await draco3d.createEncoderModule({});
const decoderModule: any = await draco3d.createDecoderModule({});

type Attribute = { kind: string; type: "Float" | "UInt16"; components: number; values: ArrayLike<number> };
type Mesh = { faces: Uint32Array; points: number; attributes: Attribute[] };

/** 🎗️ A ribbon of exactly `points` points; every `seam`-th column is doubled with another texture coordinate. */
function ribbon(points: number, seam: number): Mesh {
  const positions = new Float32Array(points * 3), normals = new Float32Array(points * 3), uvs = new Float32Array(points * 2);
  const faces: number[] = [];
  let column = 0, chart = 0, at = 0;
  while (at + 1 < points) {
    const doubled = seam > 0 && at > 0 && column % seam === 0 && chart === Math.floor(column / seam) - 1;
    if (doubled) chart++;
    for (let row = 0; row < 2; row++) {
      positions.set([column * 0.01, row, Math.sin(column * 0.05) + row * 0.1 * Math.cos(column * 0.11)], (at + row) * 3);
      const n = [Math.sin(column * 0.05), row * 0.2, 1], l = Math.hypot(...n);
      normals.set(n.map((v) => v / l), (at + row) * 3);
      uvs.set([column * 0.001 + chart * 3, row], (at + row) * 2);
    }
    if (at > 0 && !doubled) faces.push(at - 2, at, at - 1, at - 1, at, at + 1);
    at += 2;
    if (!(seam > 0 && column > 0 && column % seam === 0 && chart === column / seam - 1)) column++;
  }
  if (at < points) { positions.set([column * 0.01, 0.5, 2], at * 3); normals.set([0, 0, 1], at * 3); uvs.set([9, 9], at * 2); faces.push(at - 2, at, at - 1); }
  return { faces: new Uint32Array(faces), points, attributes: [{ kind: "POSITION", type: "Float", components: 3, values: positions }, { kind: "NORMAL", type: "Float", components: 3, values: normals }, { kind: "TEX_COORD", type: "Float", components: 2, values: uvs }] };
}

let state = 5;
const random = () => (state = (state * 48271) % 2147483647) / 2147483647;
const positionsOnly = (points: number, faces: number[]): Mesh => ({ faces: new Uint32Array(faces), points, attributes: [{ kind: "POSITION", type: "Float", components: 3, values: Float32Array.from({ length: points * 3 }, random) }] });

function soup(points: number, triangles: number): Mesh {
  const faces: number[] = [];
  for (let p = 0; p + 2 < points; p += 3) faces.push(p, p + 1, p + 2);
  while (faces.length < triangles * 3) {
    const t = [0, 1, 2].map(() => Math.floor(random() * points));
    if (new Set(t).size === 3) faces.push(...t);
  }
  return positionsOnly(points, faces);
}

/** 🏝️ Separate triangles and quads. */
function pieces(count: number): Mesh {
  const faces: number[] = [];
  let at = 0;
  for (let piece = 0; piece < count; piece++) {
    faces.push(at, at + 1, at + 2);
    if (piece % 2) faces.push(at + 2, at + 1, at + 3);
    at += piece % 2 ? 4 : 3;
  }
  return positionsOnly(at, faces);
}

/** 🌟️ A fan of one vertex of very high valence, then holes around it. */
function fan(spokes: number): Mesh {
  const faces: number[] = [];
  for (let k = 1; k < spokes; k++) faces.push(0, k, k + 1);
  return positionsOnly(spokes + 1, faces);
}

function wide(components: number, type: "Float" | "UInt16"): Mesh {
  const base = ribbon(64, 0);
  base.attributes.push({ kind: "GENERIC", type, components, values: Array.from({ length: 64 * components }, (_, k) => (type === "Float" ? random() : Math.floor(random() * 65536))) });
  return base;
}

type Options = { method: "edgebreaker" | "sequential"; speed: number; dedup: boolean; bits: number };

function encode(mesh: Mesh, options: Options): { bytes: Uint8Array; ids: number[] } {
  const builder = new encoderModule.MeshBuilder();
  const source = new encoderModule.Mesh();
  builder.AddFacesToMesh(source, mesh.faces.length / 3, mesh.faces);
  const ids = mesh.attributes.map((a) => builder[`Add${a.type}Attribute`](source, encoderModule[a.kind], mesh.points, a.components, a.type === "Float" ? new Float32Array(a.values as any) : new Uint16Array(a.values as any)));
  const encoder = new encoderModule.ExpertEncoder(source);
  encoder.SetEncodingMethod(options.method === "edgebreaker" ? encoderModule.MESH_EDGEBREAKER_ENCODING : encoderModule.MESH_SEQUENTIAL_ENCODING);
  encoder.SetSpeedOptions(options.speed, options.speed);
  mesh.attributes.forEach((a, at) => { if (options.bits && a.type === "Float") encoder.SetAttributeQuantization(ids[at], a.kind === "NORMAL" ? Math.min(options.bits, 10) : options.bits); });
  const buffer = new encoderModule.DracoInt8Array();
  const length = encoder.EncodeToDracoBuffer(options.dedup, buffer);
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
  const indices = new Uint32Array(faces * 3);
  const face = new decoderModule.DracoInt32Array();
  for (let f = 0; f < faces; f++) { decoder.GetFaceFromMesh(mesh, f, face); for (let k = 0; k < 3; k++) indices[f * 3 + k] = face.GetValue(k); }
  const attributes = ids.map((id) => {
    const attribute = decoder.GetAttributeByUniqueId(mesh, id);
    const [name, array] = attribute.data_type() === 9 ? ["DT_FLOAT32", Float32Array] as const : ["DT_UINT16", Uint16Array] as const;
    const length = points * attribute.num_components();
    const size = length * array.BYTES_PER_ELEMENT;
    const pointer = decoderModule._malloc(size);
    decoder.GetAttributeDataArrayForAllPoints(mesh, attribute, decoderModule[name], size, pointer);
    const values = new array(new array(decoderModule.HEAPF32.buffer, pointer, length));
    decoderModule._free(pointer);
    return { id, values };
  });
  for (const object of [face, mesh, buffer, decoder]) decoderModule.destroy(object);
  return { indices, points, attributes };
}

function fnv(view: ArrayBufferView): string {
  let low = 0x84222325, high = 0xcbf29ce4;
  for (const byte of new Uint8Array(view.buffer, view.byteOffset, view.byteLength)) {
    low = (low ^ byte) >>> 0;
    const product = low * 0x1b3;
    high = (Math.imul(high, 0x1b3) + Math.imul(low, 0x100) + Math.floor(product / 4294967296)) >>> 0;
    low = product >>> 0;
  }
  return high.toString(16).padStart(8, "0") + low.toString(16).padStart(8, "0");
}

const limits = { faces: 1 << 21, points: 1 << 21, bytes: 1 << 29 };
const failures: string[] = [];
let checked = 0, slowest = 0, slowestName = "";

function compare(name: string, bytes: Uint8Array, ids: number[]) {
  const expected = reference(bytes, ids);
  checked++;
  try {
    const started = performance.now();
    const actual = decode(bytes, limits);
    const elapsed = performance.now() - started;
    if (elapsed > slowest) { slowest = elapsed; slowestName = name; }
    if (actual.consumed !== bytes.length) throw new Error(`consumed ${actual.consumed} of ${bytes.length}`);
    if (actual.points !== expected.points || actual.indices.length !== expected.indices.length) throw new Error(`size ${actual.points}/${actual.indices.length} != ${expected.points}/${expected.indices.length}`);
    for (let k = 0; k < expected.indices.length; k++) if (actual.indices[k] !== expected.indices[k]) throw new Error(`index ${k}`);
    for (const want of expected.attributes) {
      const got = actual.attributes.find((a: any) => a.id === want.id)!;
      if (got.values.length !== want.values.length) throw new Error(`attribute ${want.id} length`);
      for (let k = 0; k < want.values.length; k++) if (got.values[k] !== want.values[k]) throw new Error(`attribute ${want.id} at ${k}: ${got.values[k]} != ${want.values[k]}`);
    }
  } catch (error) {
    failures.push(`${name}: ${(error as Error).message}`);
  }
  return expected;
}

const encoded: unknown[] = [];
function run(name: string, parameters: Record<string, unknown>, mesh: Mesh, options: Options, keep = false) {
  const { bytes, ids } = encode(mesh, options);
  const expected = compare(name, bytes, ids);
  if (keep) encoded.push({ name, ...parameters, ...options, stream: fnv(bytes), points: expected.points, indices: fnv(expected.indices), attributes: expected.attributes.map((a) => fnv(a.values)) });
}

const sizes = [255, 256, 257, 65535, 65536, 65537, 300000];
const methods = ["edgebreaker", "sequential"] as const;
const [batch, ...rest] = process.argv.slice(2);
if (batch === "size") {
  const [points, seam, speed] = rest.map(Number);
  const mesh = ribbon(points, seam);
  for (const method of methods) {
    const keep = seam > 0 && [0, 5, 10].includes(speed);
    run(`ribbon-${points}-${seam}-${method}-${speed}`, { shape: "ribbon", size: points, seam }, mesh, { method, speed, dedup: speed % 2 === 0, bits: 16 }, keep);
  }
}
const shapes = (): [string, number, Mesh][] => [
  ["pieces", 4000, pieces(4000)],
  ["soup", 6000, soup(2000, 6000)],
  ["soup", 90000, soup(30000, 90000)],
  ["fan", 20000, fan(20000)],
  ["components", 4, wide(4, "UInt16")],
  ["components", 64, wide(64, "Float")],
  ["components", 127, wide(127, "Float")],
  ["components", 127, wide(127, "UInt16")],
];
if (batch === "shape") {
  for (const [shape, size, mesh] of shapes().slice(Number(rest[0]), Number(rest[0]) + 1)) {
    for (const method of methods) {
      for (let speed = 0; speed <= 10; speed++) {
        for (const dedup of [false, true]) {
          for (const bits of shape === "components" && speed % 5 === 0 ? [0, 14] : [14]) {
            try {
              run(`${shape}-${size}-${mesh.attributes.at(-1)!.type}-${method}-${speed}-${dedup}-${bits}`, { shape, size }, mesh, { method, speed, dedup, bits }, speed === 0 && dedup);
            } catch (error) {
              failures.push(`${shape}-${size} ${method} ${speed}: encoder/reference: ${(error as Error).message}`);
            }
          }
        }
      }
    }
  }
}

/** 🧮️ rANS with a 4096 precision, as the decoder reads it. */
function rans(symbols: number[]): number[] {
  const count = symbols.reduce((most, symbol) => Math.max(most, symbol), 0) + 1, precision = 4096, base = precision * 4;
  const frequency = new Array(count).fill(0);
  for (const symbol of symbols) frequency[symbol]++;
  const probability = frequency.map((f) => (f ? Math.max(1, Math.floor((f * precision) / symbols.length)) : 0));
  probability[probability.indexOf(Math.max(...probability))] += precision - probability.reduce((sum, value) => sum + value, 0);
  const cumulative = probability.map((_, at) => probability.slice(0, at).reduce((sum, value) => sum + value, 0));
  const data: number[] = [];
  let state = base;
  for (let at = symbols.length - 1; at >= 0; at--) {
    const symbol = symbols[at];
    while (state >= (base / precision) * 256 * probability[symbol]) { data.push(state % 256); state = Math.floor(state / 256); }
    state = Math.floor(state / probability[symbol]) * precision + (state % probability[symbol]) + cumulative[symbol];
  }
  const rest = state - base, extra = rest < 1 << 6 ? 0 : rest < 1 << 14 ? 1 : rest < 1 << 22 ? 2 : 3;
  const packed = rest + extra * 2 ** (8 * (extra + 1) - 2);
  for (let at = 0; at <= extra; at++) data.push(Math.floor(packed / 2 ** (8 * at)) & 255);
  const table = probability.flatMap((p) => (p === 0 ? [3] : p < 64 ? [p << 2] : [((p & 63) << 2) | 1, p >> 6]));
  return [count, ...table, ...varint(data.length), ...data];
}

function varint(value: number): number[] {
  const bytes: number[] = [];
  for (; value >= 128; value = Math.floor(value / 128)) bytes.push((value % 128) | 128);
  return [...bytes, value];
}

/** 🪡️ A sequential ribbon written by hand: `points` points, one triangle per further point, plain float positions. The
 * Rust test builds the same bytes from `points` and `compressed` alone. */
function crafted(points: number, compressed: boolean): { bytes: Uint8Array; ids: number[] } {
  const faces = points - 2;
  const head = [...Buffer.from("DRACO"), 2, 2, 1, 0, 0, 0, ...varint(faces), ...varint(points), compressed ? 0 : 1];
  const body: number[] = [];
  const width = points < 1 << 8 ? 1 : points < 1 << 16 ? 2 : 0;
  const symbols: number[] = [];
  let last = 0;
  for (let face = 0; face < faces; face++) {
    for (const index of [face, face + 1, face + 2]) {
      if (compressed) { const d = index - last; last = index; symbols.push(Math.abs(d) * 2 + (d < 0 ? 1 : 0)); }
      else if (width) for (let k = 0; k < width; k++) body.push((index >> (8 * k)) & 255);
      else body.push(...varint(index));
    }
  }
  if (compressed) {
    const tags = symbols.map((symbol) => 32 - Math.clz32(symbol));
    body.push(0, ...rans(tags));
    let byte = 0, used = 0;
    symbols.forEach((symbol, at) => {
      for (let k = 0; k < tags[at]; k++) { byte |= ((symbol >>> k) & 1) << used; if (++used === 8) { body.push(byte); byte = 0; used = 0; } }
    });
    if (used) body.push(byte);
  }
  const positions = Float32Array.from({ length: points * 3 }, (_, k) => (k % 3 === 0 ? Math.floor(k / 3) : k % 3 === 1 ? Math.floor(k / 3) % 2 : 0));
  const tail = [1, 1, 0, 9, 3, 0, 0, 0];
  const bytes = new Uint8Array(head.length + body.length + tail.length + positions.byteLength);
  bytes.set(head); bytes.set(body, head.length); bytes.set(tail, head.length + body.length); bytes.set(new Uint8Array(positions.buffer), head.length + body.length + tail.length);
  return { bytes, ids: [0] };
}

const rebuilt: unknown[] = [];
if (batch === "crafted") {
  for (const points of sizes) {
    for (const compressed of [false, true]) {
      const { bytes, ids } = crafted(points, compressed);
      const expected = compare(`crafted-${points}-${compressed}`, bytes, ids);
      rebuilt.push({ points, compressed, length: bytes.length, stream: fnv(bytes), indices: fnv(expected.indices), positions: fnv(expected.attributes[0].values) });
    }
  }
}

if (batch) {
  console.log("BATCH " + JSON.stringify({ checked, failures, slowest, slowestName, rebuilt, encoded }));
} else {
  const batches = [["crafted"], ...sizes.flatMap((points) => [0, 16].flatMap((seam) => Array.from({ length: 11 }, (_, speed) => ["size", `${points}`, `${seam}`, `${speed}`]))), ...Array.from({ length: 8 }, (_, at) => ["shape", `${at}`])];
  for (const next of batches) {
    const child = spawnSync(process.execPath, [fileURLToPath(import.meta.url), ...next], { encoding: "utf8", maxBuffer: 1 << 26 });
    const line = child.stdout.split("\n").find((text) => text.startsWith("BATCH "));
    if (!line) { failures.push(`${next.join(" ")}: no result, exit ${child.status} signal ${child.signal} ${child.stderr.slice(-200)}`); continue; }
    const result = JSON.parse(line.slice(6));
    checked += result.checked;
    failures.push(...result.failures);
    rebuilt.push(...result.rebuilt);
    encoded.push(...result.encoded);
    if (result.slowest > slowest) { slowest = result.slowest; slowestName = result.slowestName; }
  }
  if (!failures.length) writeFileSync(join(out, "sizes.json"), JSON.stringify({ crafted: rebuilt, encoded }, null, 1) + "\n");
  console.log(`batches ${batches.length}, checked ${checked}, failed ${failures.length}, slowest ${slowest.toFixed(0)} ms ${slowestName}`);
  for (const failure of failures.slice(0, 30)) console.log(failure);
}
