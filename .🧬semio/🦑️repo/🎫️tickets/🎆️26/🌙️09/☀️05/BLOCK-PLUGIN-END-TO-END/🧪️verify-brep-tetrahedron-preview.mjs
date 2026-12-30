import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { validateBytes } from "gltf-validator";
import { Vector3 } from "three";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { verifyTetrahedronTriangles } from "./🧪️brep-tetrahedron-oracle.mjs";

const [packPath] = process.argv.slice(2);
assert.ok(packPath);
const [glb, carrier, rawFixture] = await Promise.all([
  readFile(packPath + ".glb"),
  readFile(packPath + ".sbrep"),
  readFile("✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-solid/🔣️.json", "utf8"),
]);
const fixture = JSON.parse(rawFixture);
const inspection = await validateBytes(new Uint8Array(glb));
assert.equal(inspection.issues.numErrors, 0);
const jsonExtent = glb.readUInt32LE(12);
const json = JSON.parse(glb.toString("utf8", 20, 20 + jsonExtent));
const view = json.bufferViews[json.extensions.SEMIO_brep.bufferView];
const start = 28 + jsonExtent + (view.byteOffset ?? 0);
assert.deepEqual(glb.subarray(start, start + view.byteLength), carrier);
const loaded = await new GLTFLoader().parseAsync(Uint8Array.from(glb).buffer, "");
const meshes = loaded.scene.getObjectsByProperty("isMesh", true);
assert.equal(meshes.length, 1);
const geometry = meshes[0].geometry;
const positions = geometry.getAttribute("position");
const indices = geometry.index;
assert.equal(indices.count, fixture.topology.faces.length * 3);
const triangles = Array.from({ length: indices.count / 3 }, (_, face) =>
  [0, 1, 2].map(corner => new Vector3().fromBufferAttribute(positions, indices.getX(face * 3 + corner))));
verifyTetrahedronTriangles(triangles, fixture.expected);
console.log("glTF Validator and Three.js confirmed four correctly wound triangles and an exact original carrier");
