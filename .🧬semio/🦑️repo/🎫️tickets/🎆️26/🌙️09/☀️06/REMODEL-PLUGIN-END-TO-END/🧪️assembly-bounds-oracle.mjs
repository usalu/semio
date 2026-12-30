/** 🧰️ Independently checks the shared component Model framing fixture. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Box3, BufferGeometry, Float32BufferAttribute, Group, Mesh } from "three";

const [path] = process.argv.slice(2);
const vector = JSON.parse(await readFile(path, "utf8"));
const geometry = new BufferGeometry();
geometry.setAttribute("position", new Float32BufferAttribute(vector.vertices, 3));
geometry.setIndex(vector.triangles);
const document = new Group();
document.scale.setScalar(vector.document.scale);
document.position.fromArray(vector.document.translation);
for (const occurrence of vector.occurrences) {
  const mesh = new Mesh(geometry);
  mesh.name = occurrence.id;
  mesh.position.fromArray(occurrence.translation);
  document.add(mesh);
}
const box = new Box3().setFromObject(document);
assert.deepEqual([box.min.toArray(), box.max.toArray()], vector.expected);
assert.equal(new Set(document.children.map(mesh => mesh.geometry)).size, 1);
console.log("Shared geometry and assembly bounds match Three.js.");
