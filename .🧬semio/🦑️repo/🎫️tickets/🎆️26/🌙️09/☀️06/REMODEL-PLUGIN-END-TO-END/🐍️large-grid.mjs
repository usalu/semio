/** 🧱️ Writes a deterministic indexed GLB for the large backup journey. */
import { writeFile } from "node:fs/promises";
export async function writeGridV1(path, size = "large") {
if (!path) throw Error("Provide the output path");
if (size !== "large" && size !== "normal") throw Error("Unsupported grid size");
const [width, height] = size === "large" ? [500, 500] : [320, 251];
const vertices = width * height, triangles = 2 * (width - 1) * (height - 1);
const positions = Buffer.alloc(vertices * 12), indices = Buffer.alloc(triangles * 12);
let vertex = 0, index = 0, lowY = Infinity, highY = -Infinity;
for (let row = 0; row < height; row++) {
  const z = 2 * row / (height - 1) - 1;
  for (let column = 0; column < width; column++) {
    const x = 2 * column / (width - 1) - 1;
    positions.writeFloatLE(x, vertex * 12);
    const y = Math.fround(0.2 * Math.sin(5 * x) * Math.cos(5 * z));
    lowY = Math.min(lowY, y); highY = Math.max(highY, y);
    positions.writeFloatLE(y, vertex * 12 + 4);
    positions.writeFloatLE(z, vertex * 12 + 8);
    if (row + 1 < height && column + 1 < width) for (const value of [vertex, vertex + width, vertex + 1, vertex + 1, vertex + width, vertex + width + 1]) indices.writeUInt32LE(value, 4 * index++);
    vertex++;
  }
}
const binary = Buffer.concat([positions, indices]);
const model = { asset: { version: "2.0" }, scene: 0, scenes: [{ nodes: [0] }], nodes: [{ mesh: 0 }],
  meshes: [{ primitives: [{ attributes: { POSITION: 0 }, indices: 1 }] }], buffers: [{ byteLength: binary.length }],
  bufferViews: [{ buffer: 0, byteLength: positions.length, target: 34962 }, { buffer: 0, byteOffset: positions.length, byteLength: indices.length, target: 34963 }],
  accessors: [{ bufferView: 0, componentType: 5126, count: vertices, type: "VEC3", min: [-1, lowY, -1], max: [1, highY, 1] },
    { bufferView: 1, componentType: 5125, count: triangles * 3, type: "SCALAR" }] };
const json = Buffer.from(JSON.stringify(model));
const padded = Buffer.alloc((json.length + 3) & ~3, 32); json.copy(padded);
const header = Buffer.alloc(20); header.write("glTF"); header.writeUInt32LE(2, 4); header.writeUInt32LE(28 + padded.length + binary.length, 8);
header.writeUInt32LE(padded.length, 12); header.write("JSON", 16);
const chunk = Buffer.alloc(8); chunk.writeUInt32LE(binary.length); chunk.write("BIN\0", 4);
await writeFile(path, Buffer.concat([header, padded, chunk, binary]));
return { vertices, triangles, bytes: 28 + padded.length + binary.length };
}
export const writeLargeGridV1 = path => writeGridV1(path, "large");
if (import.meta.main) console.log(await writeGridV1(process.argv[2], process.argv[3] ?? "large"));
