/** 🔮️ three.js reads the committed OBJ and STL goldens, and the binary STL and 3MF of a harness run when its folder is given, and compares bounds, objects and volume with the fixture document. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { Box3, Matrix4, Quaternion, Vector3 } from "three";
import { unzipSync } from "three/examples/jsm/libs/fflate.module.js";
import { OBJLoader } from "three/examples/jsm/loaders/OBJLoader.js";
import { STLLoader } from "three/examples/jsm/loaders/STLLoader.js";

const { document, golden } = JSON.parse(readFileSync(new URL("../🧫️fixtures/🔣️.json", import.meta.url), "utf8"));
const byId = (rows) => Object.fromEntries(rows.map((row) => [row.id, row]));
const parts = byId(document.parts);
const containers = byId(document.containers);
const width = (shape) => (shape.kind === "cylinder" ? 2 * shape.radius : shape.width);

const offsets = new Map();
let cursor = 0;
for (const key of [...new Set(document.placements.map((row) => `${row.containerId}#${row.containerCopy}`))].sort()) {
  offsets.set(key, cursor);
  cursor += width(containers[key.split("#")[0]].shape) + 100;
}

const corners = (shape) =>
  shape.kind === "box"
    ? [...Array(8).keys()].map((i) => new Vector3(i & 1 ? shape.width : 0, i & 2 ? shape.depth : 0, i & 4 ? shape.height : 0))
    : [...Array(shape.positions.length / 3).keys()].map((i) => new Vector3().fromArray(shape.positions, 3 * i));

const expected = new Map(
  document.placements.map((row) => {
    const { x, y, z, qx, qy, qz, qw } = row.pose;
    const offset = offsets.get(`${row.containerId}#${row.containerCopy}`);
    const matrix = new Matrix4().compose(new Vector3(x + offset, y, z), new Quaternion(qx, qy, qz, qw), new Vector3(1, 1, 1));
    const points = corners(parts[row.partId].shape).map((point) => point.applyMatrix4(matrix));
    return [`${row.partId}:${row.copy}@${row.containerId}:${row.containerCopy}`, new Box3().setFromPoints(points)];
  }),
);
const scene = [...expected.values()].reduce((all, box) => all.union(box), new Box3());
const sceneVolume = document.placements.reduce((sum, row) => sum + (parts[row.partId].shape.kind === "box" ? 20 * 10 * 30 : 12 ** 3 / 6), 0);

const close = (a, b, what) => assert.ok(a.distanceTo(b) < 1e-4, `${what}: ${a.toArray()} is not ${b.toArray()}`);
const sameBox = (a, b, what) => (close(a.min, b.min, `${what} min`), close(a.max, b.max, `${what} max`));

function volume(position) {
  let six = 0;
  for (let i = 0; i < position.count; i += 3) {
    const [a, b, c] = [0, 1, 2].map((k) => new Vector3().fromBufferAttribute(position, i + k));
    six += a.dot(b.cross(c));
  }
  return six / 6;
}

function checkStl(geometry, what) {
  geometry.computeBoundingBox();
  sameBox(geometry.boundingBox, scene, what);
  assert.ok(Math.abs(volume(geometry.getAttribute("position")) - sceneVolume) < 0.01, `${what} volume`);
}

const objects = new OBJLoader().parse(golden.obj).children;
assert.deepEqual(objects.map((object) => object.name), [...expected.keys()]);
for (const object of objects) sameBox(new Box3().setFromObject(object, true), expected.get(object.name), object.name);
checkStl(new STLLoader().parse(golden.stl), "ascii stl");

const out = process.argv[2];
if (out) {
  const binary = readFileSync(join(out, "stl.bin"));
  checkStl(new STLLoader().parse(binary.buffer.slice(binary.byteOffset, binary.byteOffset + binary.byteLength)), "binary stl");
  const model = new TextDecoder().decode(unzipSync(new Uint8Array(readFileSync(join(out, "3mf"))))["3D/3dmodel.model"]);
  const meshes = [...model.matchAll(/<object id="(\d+)"[^>]*name="([^"]*)">(.*?)<\/object>/g)].map(([, id, name, body]) => [id, { name, points: [...body.matchAll(/<vertex x="([^"]*)" y="([^"]*)" z="([^"]*)"\/>/g)].map((m) => new Vector3(+m[1], +m[2], +m[3])) }]);
  const resources = new Map(meshes);
  assert.deepEqual([...resources.values()].map((mesh) => mesh.name).sort(), [...new Set(document.placements.map((row) => row.partId))].sort());
  const items = [...model.matchAll(/<item objectid="(\d+)" transform="([^"]*)"\/>/g)];
  assert.equal(items.length, document.placements.length);
  items.forEach(([, id, transform], at) => {
    const m = transform.split(" ").map(Number);
    const matrix = new Matrix4().set(m[0], m[3], m[6], m[9], m[1], m[4], m[7], m[10], m[2], m[5], m[8], m[11], 0, 0, 0, 1);
    sameBox(new Box3().setFromPoints(resources.get(id).points.map((point) => point.clone().applyMatrix4(matrix))), [...expected.values()][at], `3mf item ${at}`);
  });
}
console.log("three.js oracle ok");
