import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { createRequire } from "node:module";
import { OBJLoader } from "three/examples/jsm/loaders/OBJLoader.js";
import { STLLoader } from "three/examples/jsm/loaders/STLLoader.js";
import { PLYLoader } from "three/examples/jsm/loaders/PLYLoader.js";
import { NodeIO } from "@gltf-transform/core";
import { strict as assert } from "node:assert";

export type FormatCase = { extension: string; min: number[]; max: number[]; name: string; bytes: Buffer };
const fixture = JSON.parse(await readFile(join(import.meta.dir, "model-formats-fixture.json"), "utf8"));
assert.equal(fixture.version, 1);
const points: number[][] = fixture.points;
assert.equal(points.length, 3);
const binary = Buffer.alloc(36);
points.flat().forEach((value, index) => binary.writeFloatLE(value, index * 4));
const indices = Buffer.from([0, 0, 1, 0, 2, 0]);
const gltf = JSON.stringify({ asset: { version: "2.0" }, scene: 0, scenes: [{ nodes: [0] }], nodes: [{ mesh: 0 }], meshes: [{ primitives: [{ attributes: { POSITION: 0 }, indices: 1 }] }], accessors: [{ bufferView: 0, componentType: 5126, count: 3, type: "VEC3", min: [0, 0, 0], max: [2, 3, 1] }, { bufferView: 1, componentType: 5123, count: 3, type: "SCALAR" }], bufferViews: [{ buffer: 0, byteLength: 36 }, { buffer: 1, byteLength: 6 }], buffers: [{ byteLength: 36, uri: `data:application/octet-stream;base64,${binary.toString("base64")}` }, { byteLength: 6, uri: `data:application/octet-stream;base64,${indices.toString("base64")}` }] });
const obj = points.map(p => `v ${p.join(" ")}`).join("\n") + "\nf 1 2 3\n";
const stl = `solid triangle\n facet normal 0 0 0\n  outer loop\n${points.map(p => `   vertex ${p.join(" ")}`).join("\n")}\n  endloop\n endfacet\nendsolid triangle\n`;
const ply = `ply\nformat ascii 1.0\nelement vertex 3\nproperty float x\nproperty float y\nproperty float z\nelement face 1\nproperty list uchar int vertex_indices\nend_header\n${points.map(p => p.join(" ")).join("\n")}\n3 0 1 2\n`;
const contents: Record<string, string> = { gltf, obj, stl, ply };
export const cases: FormatCase[] = fixture.formats.map((row: { extension: string; min: number[]; max: number[] }) => ({ ...row, name: `fixture-${row.extension}.${row.extension}`, bytes: Buffer.from(contents[row.extension]) }));

/** 🧪️ Uses third-party parsers to independently verify the actual input triangles. */
export async function verifyInputs(): Promise<void> {
  const validator = createRequire(import.meta.url)("gltf-validator");
  const report = await validator.validateBytes(new Uint8Array(cases[0]!.bytes), { uri: cases[0]!.name });
  assert.equal(report.issues.numErrors, 0);
  const objMesh = new OBJLoader().parse(obj).children[0] as unknown as { geometry: { getAttribute(name: string): { array: ArrayLike<number> } } };
  const buffer = (text: string) => new TextEncoder().encode(text).buffer;
  const attrs = [objMesh.geometry.getAttribute("position"), new STLLoader().parse(buffer(stl)).getAttribute("position"), new PLYLoader().parse(buffer(ply)).getAttribute("position")];
  for (const attr of attrs) assert.deepEqual(Array.from(attr.array), points.flat());
}

/** 🔎️ Opens each resulting GLB with glTF-Transform and compares its geometry to the neutral bounds. */
export async function verifyConvertedGlb(url: string, row: FormatCase): Promise<void> {
  assert(url.startsWith("data:model/gltf-binary;base64,"));
  const glb = Buffer.from(url.slice(url.indexOf(",") + 1), "base64");
  const doc = await new NodeIO().readBinary(new Uint8Array(glb));
  const primitives = doc.getRoot().listMeshes().flatMap(mesh => mesh.listPrimitives());
  assert.equal(primitives.length, 1);
  const primitive = primitives[0]!;
  const positions = primitive.getAttribute("POSITION")?.getArray();
  assert(positions && positions.length === 9);
  assert.equal(primitive.getIndices()?.getCount() ?? positions.length / 3, 3);
  for (let axis = 0; axis < 3; axis++) {
    const values = [Number(positions[axis]), Number(positions[axis + 3]), Number(positions[axis + 6])];
    assert(Math.abs(Math.min(...values) - row.min[axis]!) < 1e-6, `${row.name} min ${axis}`);
    assert(Math.abs(Math.max(...values) - row.max[axis]!) < 1e-6, `${row.name} max ${axis}`);
  }
}

if (process.argv.includes("--verify-model-inputs")) { await verifyInputs(); console.log("Independent model input parsers: pass"); }
