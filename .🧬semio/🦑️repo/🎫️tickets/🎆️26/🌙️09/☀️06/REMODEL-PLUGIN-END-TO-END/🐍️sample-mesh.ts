/** 🗿️ Converts the reconstruction of our own textured-statue scene (OBJ and PNG atlas) into the site's finished-model sample: a GLB with an embedded JPEG texture, cropped to the figure and its plinth, validated by gltf-validator and read back by glTF-Transform.
 * The vertices are written z-up with the plinth resting on z = 0 and centred on the origin: the Model window's world is z-up and the model importer takes positions as they are, without node transforms.
 * Usage (repo root): bun <this file> <mesh.obj> <atlas.png> <out.glb> [radius] [floor] */
import { createRequire } from "node:module";
import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";

const load = createRequire(resolve("package.json"));
const sharp = load("sharp"), validator = load("gltf-validator"), { NodeIO } = load("@gltf-transform/core");
const [objPath, atlasPath, outPath, radiusText = "0.5", floorText = "0.006"] = process.argv.slice(2);
if (!objPath || !atlasPath || !outPath) throw new Error("usage: sample-mesh.ts <mesh.obj> <atlas.png> <out.glb> [radius] [floor]");

const positions: number[][] = [], uvs: number[][] = [], faces: string[][] = [];
for (const line of readFileSync(objPath, "utf8").split("\n")) {
  const [kind, ...parts] = line.trim().split(/\s+/);
  if (kind === "v") positions.push(parts.slice(0, 3).map(Number));
  else if (kind === "vt") uvs.push(parts.slice(0, 2).map(Number));
  else if (kind === "f") for (let i = 1; i + 1 < parts.length; i++) faces.push([parts[0]!, parts[i]!, parts[i + 1]!]);
}
const corner = (token: string): [number, number] => {
  const [v, t] = token.split("/");
  return [Number(v) - 1, Number(t) - 1];
};
const radius = Number(radiusText), floor = Number(floorText);
const kept = faces.filter((face) => face.every((token) => {
  const p = positions[corner(token)[0]]!;
  return Math.hypot(p[0]!, p[2]!) < radius && p[1]! > floor;
}));

const used = kept.flatMap((face) => face.map((token) => positions[corner(token)[0]]!));
const span = (axis: number): [number, number] => used.reduce<[number, number]>(([low, high], p) => [Math.min(low, p[axis]!), Math.max(high, p[axis]!)], [Infinity, -Infinity]);
const ground = span(1)[0], plinth = used.filter((p) => p[1]! < ground + 0.1);
const centre = [0, 2].map((axis) => (plinth.reduce((low, p) => Math.min(low, p[axis]!), Infinity) + plinth.reduce((high, p) => Math.max(high, p[axis]!), -Infinity)) / 2);
const upright = (p: number[]): number[] => [p[0]! - centre[0]!, centre[1]! - p[2]!, p[1]! - ground];
const turned = (n: number[]): number[] => [n[0]!, -n[2]!, n[1]!];

const normals = new Map<string, number[]>();
const key = (index: number): string => positions[index]!.join(" ");
for (const face of kept) {
  const [a, b, c] = face.map((token) => positions[corner(token)[0]]!);
  const u = [0, 1, 2].map((i) => b![i]! - a![i]!), w = [0, 1, 2].map((i) => c![i]! - a![i]!);
  const n = [u[1]! * w[2]! - u[2]! * w[1]!, u[2]! * w[0]! - u[0]! * w[2]!, u[0]! * w[1]! - u[1]! * w[0]!];
  for (const token of face) {
    const sum = normals.get(key(corner(token)[0])) ?? [0, 0, 0];
    normals.set(key(corner(token)[0]), sum.map((value, i) => value + n[i]!));
  }
}

const slots = new Map<string, number>(), position: number[] = [], normal: number[] = [], uv: number[] = [], indices: number[] = [];
for (const face of kept)
  for (const token of face) {
    let slot = slots.get(token);
    if (slot === undefined) {
      slot = slots.size;
      slots.set(token, slot);
      const [v, t] = corner(token);
      const n = normals.get(key(v))!, length = Math.hypot(...n) || 1;
      position.push(...upright(positions[v]!));
      normal.push(...turned(Math.hypot(...n) === 0 ? [0, 1, 0] : n.map((value) => value / length)));
      uv.push(uvs[t]![0]!, 1 - uvs[t]![1]!);
    }
    indices.push(slot);
  }

const image: Buffer = await sharp(atlasPath).removeAlpha().resize(1024, 1024, { fit: "inside", withoutEnlargement: true }).jpeg({ quality: 88 }).toBuffer();
const parts: Buffer[] = [], views: object[] = [];
let offset = 0;
const view = (data: Buffer, target?: number): number => {
  views.push({ buffer: 0, byteOffset: offset, byteLength: data.length, ...(target ? { target } : {}) });
  const padded = Buffer.concat([data, Buffer.alloc((4 - (data.length % 4)) % 4)]);
  parts.push(padded);
  offset += padded.length;
  return views.length - 1;
};
const floats = (values: number[]): Buffer => Buffer.from(new Float32Array(values).buffer);
const count = slots.size;
const axis = (pick: (...values: number[]) => number): number[] => [0, 1, 2].map((i) => {
  let found = Math.fround(position[i]!);
  for (let at = i; at < position.length; at += 3) found = pick(found, Math.fround(position[at]!));
  return found;
});
const accessors = [
  { bufferView: view(floats(position), 34962), componentType: 5126, count, type: "VEC3", min: axis(Math.min), max: axis(Math.max) },
  { bufferView: view(floats(normal), 34962), componentType: 5126, count, type: "VEC3" },
  { bufferView: view(floats(uv), 34962), componentType: 5126, count, type: "VEC2" },
  { bufferView: view(Buffer.from(new Uint32Array(indices).buffer), 34963), componentType: 5125, count: indices.length, type: "SCALAR" },
];
const imageView = view(image);
const json = {
  asset: { version: "2.0", generator: "semio sample-mesh" },
  scene: 0,
  scenes: [{ nodes: [0] }],
  nodes: [{ mesh: 0, name: "figure" }],
  meshes: [{ primitives: [{ attributes: { POSITION: 0, NORMAL: 1, TEXCOORD_0: 2 }, indices: 3, material: 0, mode: 4 }] }],
  materials: [{ pbrMetallicRoughness: { baseColorTexture: { index: 0 }, metallicFactor: 0, roughnessFactor: 1 } }],
  textures: [{ source: 0 }],
  images: [{ bufferView: imageView, mimeType: "image/jpeg" }],
  accessors,
  bufferViews: views,
  buffers: [{ byteLength: offset }],
};
const text = Buffer.from(JSON.stringify(json));
const head = Buffer.concat([text, Buffer.alloc((4 - (text.length % 4)) % 4, 0x20)]);
const chunk = (type: number, data: Buffer): Buffer => {
  const prefix = Buffer.alloc(8);
  prefix.writeUInt32LE(data.length, 0);
  prefix.writeUInt32LE(type, 4);
  return Buffer.concat([prefix, data]);
};
const body = Buffer.concat([chunk(0x4e4f534a, head), chunk(0x004e4942, Buffer.concat(parts))]);
const header = Buffer.alloc(12);
header.writeUInt32LE(0x46546c67, 0);
header.writeUInt32LE(2, 4);
header.writeUInt32LE(12 + body.length, 8);
const glb = Buffer.concat([header, body]);

const report = await validator.validateBytes(new Uint8Array(glb));
if (report.issues.numErrors > 0) throw new Error(JSON.stringify(report.issues.messages.slice(0, 5)));
const document = await new NodeIO().readBinary(new Uint8Array(glb));
const primitive = document.getRoot().listMeshes()[0].listPrimitives()[0];
const texture = primitive.getMaterial().getBaseColorTexture();
if (primitive.getIndices().getCount() !== indices.length || !texture?.getImage()?.length) throw new Error("the written model does not read back");
writeFileSync(outPath, glb);
const bounds = load("@gltf-transform/functions").getBounds(document.getRoot().listScenes()[0]);
if (Math.abs(bounds.min[2]) > 1e-6 || bounds.max[2] - bounds.min[2] < bounds.max[0] - bounds.min[0]) throw new Error(`the model does not stand on the ground: ${JSON.stringify(bounds)}`);
console.log(JSON.stringify({ bounds, png: (await sharp(image).png().toBuffer()).length, bytes: glb.length, vertices: count, triangles: indices.length / 3, errors: report.issues.numErrors, warnings: report.issues.numWarnings, texture: texture.getSize() }));
