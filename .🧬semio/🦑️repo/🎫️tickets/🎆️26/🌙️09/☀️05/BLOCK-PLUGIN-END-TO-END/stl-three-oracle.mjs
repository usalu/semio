import { readFile } from "node:fs/promises";
import { STLLoader } from "three/addons/loaders/STLLoader.js";
import assert from "node:assert/strict";

const path = "✏️s/🔌️plugins/🧩️puzzle/🔨️modules/🧩️assembly/🧪️tests/🧫️fixtures/binary-stl-stream.json";
const fixture = JSON.parse(await readFile(path, "utf8"));
const bytes = Buffer.from(fixture.expectedHex, "hex");
const geometry = new STLLoader().parse(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength));
const positions = Array.from(geometry.getAttribute("position").array);
const normals = Array.from(geometry.getAttribute("normal").array);
assert.deepEqual(positions, fixture.triangles.flat(2).map(value => value * fixture.scale));
assert.deepEqual(normals, fixture.expectedNormals.flatMap(normal => [...normal, ...normal, ...normal]));
assert.equal(bytes.readUInt32LE(80), fixture.triangles.length);
console.log("Three STLLoader fixture oracle passed", fixture.triangles.length, "triangles");
