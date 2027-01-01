import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Document, NodeIO } from "@gltf-transform/core";
import { Matrix4, Quaternion, Vector3 } from "three";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";

const path = process.argv[2];
assert.ok(path, "Pass the checked GLB triangle fixture");
const law = JSON.parse(await readFile(path, "utf8"));
const nodeIo = new NodeIO();
const round = value => Math.round(value * 1e9) / 1e9 || 0;
const key = (face) => [0, 1, 2].map(start =>
  JSON.stringify([0, 1, 2].map(at => face[(start + at) % 3].map(round))),
).sort()[0];

for (const lawCase of law.cases) {
  const input = new Document();
  const buffer = input.createBuffer();
  const position = input.createAccessor().setBuffer(buffer).setType("VEC3")
    .setArray(Float32Array.from(law.positions.flat()));
  const primitive = input.createPrimitive().setAttribute("POSITION", position).setMode(lawCase.mode);
  if (lawCase.indices) {
    primitive.setIndices(input.createAccessor().setBuffer(buffer).setType("SCALAR")
      .setArray(Uint16Array.from(lawCase.indices)));
  }
  const mesh = input.createMesh().addPrimitive(primitive);
  const object = input.createNode().setMesh(mesh)
    .setTranslation(lawCase.node.translation).setScale(lawCase.node.scale);
  input.createScene().addChild(object);
  const bytes = await nodeIo.writeBinary(input);
  const source = bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength);
  const asset = await new GLTFLoader().parseAsync(source, "");
  asset.scene.updateMatrixWorld(true);
  const model = asset.scene.getObjectByProperty("isMesh", true);
  assert.ok(model, lawCase.name);
  const from = model.geometry.getAttribute("position");
  const index = model.geometry.getIndex();
  const piece = lawCase.piece;
  const transform = new Matrix4().compose(new Vector3(...piece.translation),
    new Quaternion(...piece.rotation).normalize(), new Vector3(...piece.scale));
  transform.multiply(new Matrix4().makeRotationX(Math.PI / 2)).multiply(model.matrixWorld);
  const reverse = transform.determinant() < 0;
  const actual = [];
  for (let at = 0; at < (index?.count ?? from.count); at += 3) {
    const order = reverse ? [0, 2, 1] : [0, 1, 2];
    actual.push(order.map(offset => new Vector3().fromBufferAttribute(from,
      index ? index.getX(at + offset) : at + offset).applyMatrix4(transform).toArray()));
  }
  assert.deepEqual(actual.map(key), lawCase.faces.map(key), lawCase.name);
}
console.log("Three GLTFLoader confirmed", law.cases.length, "ordered and posed triangle cases");


if (process.argv[3]) {
  const sceneLaw = JSON.parse(await readFile(process.argv[3], "utf8"));
  const text = JSON.stringify(sceneLaw.document);
  const metadata = Buffer.alloc(Math.ceil(Buffer.byteLength(text) / 4) * 4, 32);
  metadata.write(text);
  const binary = Buffer.alloc(sceneLaw.document.buffers[0].byteLength);
  sceneLaw.positions.flat().forEach((value, index) => binary.writeFloatLE(value, 4 * index));
  sceneLaw.indices.forEach((value, index) => binary.writeUInt16LE(value, 36 + 2 * index));
  const result = Buffer.alloc(28 + metadata.length + binary.length);
  result.write("glTF", 0);
  result.writeUInt32LE(2, 4);
  result.writeUInt32LE(result.length, 8);
  result.writeUInt32LE(metadata.length, 12);
  result.write("JSON", 16);
  metadata.copy(result, 20);
  result.writeUInt32LE(binary.length, 20 + metadata.length);
  Buffer.from([0x42, 0x49, 0x4e, 0]).copy(result, 24 + metadata.length);
  binary.copy(result, 28 + metadata.length);
  const asset = await new GLTFLoader().parseAsync(result.buffer.slice(result.byteOffset, result.byteOffset + result.byteLength), "");
  asset.scene.updateMatrixWorld(true);
  const triangleKeys = [];
  let lines = 0;
  let materials = false;
  asset.scene.traverse(model => {
    if (model.isLine) { lines++; return; }
    if (!model.isMesh) return;
    materials ||= Boolean(model.material);
    const from = model.geometry.getAttribute("position");
    const index = model.geometry.getIndex();
    const transform = new Matrix4().makeTranslation(...sceneLaw.translation)
      .multiply(new Matrix4().makeRotationX(Math.PI / 2)).multiply(model.matrixWorld);
    for (let at = 0; at < index.count; at += 3) {
      triangleKeys.push(key([0, 1, 2].map(offset => new Vector3()
        .fromBufferAttribute(from, index.getX(at + offset)).applyMatrix4(transform).toArray())));
    }
  });
  assert.equal(lines, sceneLaw.summary.non_surface_primitives);
  assert.equal(materials, sceneLaw.summary.has_materials);
  assert.equal(triangleKeys.length, sceneLaw.summary.faces);
  assert.deepEqual(triangleKeys, sceneLaw.faces.map(key));
  console.log("Three GLTFLoader confirmed default scene selection, hierarchy, and repeated mesh instance counts");
}
