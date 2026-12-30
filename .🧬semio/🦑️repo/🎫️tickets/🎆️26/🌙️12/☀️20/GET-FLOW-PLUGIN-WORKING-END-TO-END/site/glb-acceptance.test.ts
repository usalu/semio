import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { inspectGlb } from "./glb-acceptance.ts";

function boxGlb(): Buffer {
  const vertices = [[0,0,0],[1,0,0],[1,1,0],[0,1,0],[0,0,1],[1,0,1],[1,1,1],[0,1,1]];
  const triangles = [0,1,2,0,2,3,4,6,5,4,7,6,0,4,5,0,5,1,1,5,6,1,6,2,2,6,7,2,7,3,3,7,4,3,4,0];
  const bin = Buffer.alloc(vertices.length * 12 + triangles.length * 2);
  vertices.flat().forEach((value, i) => bin.writeFloatLE(value, i * 4));
  triangles.forEach((value, i) => bin.writeUInt16LE(value, 96 + i * 2));
  const doc = { asset: { version: "2.0" }, meshes: [{ primitives: [{ attributes: { POSITION: 0 }, indices: 1 }] }], accessors: [{ bufferView: 0, componentType: 5126, count: 8, type: "VEC3" }, { bufferView: 1, componentType: 5123, count: 36, type: "SCALAR" }], bufferViews: [{ buffer: 0, byteLength: 96 }, { buffer: 0, byteOffset: 96, byteLength: 72 }] };
  const text = Buffer.from(JSON.stringify(doc)), padded = Buffer.alloc(Math.ceil(text.length / 4) * 4, 32); text.copy(padded);
  const bytes = Buffer.alloc(28 + padded.length + bin.length);
  bytes.write("glTF"); bytes.writeUInt32LE(2, 4); bytes.writeUInt32LE(bytes.length, 8);
  bytes.writeUInt32LE(padded.length, 12); bytes.write("JSON", 16); padded.copy(bytes, 20);
  bytes.writeUInt32LE(bin.length, 20 + padded.length); bytes.write("BIN\0", 24 + padded.length); bin.copy(bytes, 28 + padded.length);
  return bytes;
}

test("independent GLB reader validates box data and rejects corruption", () => {
  const valid = boxGlb(), db = new Database();
  try { expect(inspectGlb(valid)).toEqual({ ...(db.query("select 8 as vertices, 36 as indices").get() as object), extent: [1, 1, 1] }); } finally { db.close(); }
  const badMagic = Buffer.from(valid); badMagic[0] = 0;
  expect(() => inspectGlb(badMagic)).toThrow();
  const badLength = Buffer.from(valid); badLength.writeUInt32LE(valid.length - 4, 8);
  expect(() => inspectGlb(badLength)).toThrow();
  const badIndex = Buffer.from(valid); badIndex.writeUInt16LE(8, valid.length - 2);
  expect(() => inspectGlb(badIndex)).toThrow();
  const flat = Buffer.from(valid), binStart = 28 + valid.readUInt32LE(12);
  for (let i = 0; i < 8; i++) flat.writeFloatLE(0, binStart + i * 12 + 8);
  expect(() => inspectGlb(flat)).toThrow();
});
