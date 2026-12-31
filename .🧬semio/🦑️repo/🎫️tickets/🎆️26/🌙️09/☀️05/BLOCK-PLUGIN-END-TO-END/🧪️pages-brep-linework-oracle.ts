
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import gltfValidator from "gltf-validator";
import { verifyExactSimplexBrepLines } from "./🧪️brep-tetrahedron-oracle.mjs";

const base = new URL("./🗑️generated/tetra-linework.glb", import.meta.url);
const fixture = "✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-solid/🔣️.json";
const expected = JSON.parse(readFileSync(fixture, "utf8")).expected.previewVerticesMetresYUp;
const bytes = readFileSync(base);
const jsonEnd = 20 + bytes.readUInt32LE(12);
const manifest = JSON.parse(bytes.toString("utf8", 20, jsonEnd));

{
  const validated = await gltfValidator.validateBytes(bytes);
  assert.equal(validated.issues.numErrors, 0);
  verifyExactSimplexBrepLines(bytes, manifest, jsonEnd + 8, expected);
  const aliased = structuredClone(manifest);
  aliased.extensions.SEMIO_brep_topology.bufferView = aliased.extensions.SEMIO_brep.bufferView;
  assert.throws(() => verifyExactSimplexBrepLines(bytes, aliased, jsonEnd + 8, expected));
}

{
  const changed = Buffer.from(bytes);
  const view = manifest.bufferViews[manifest.extensions.SEMIO_brep_topology.bufferView];
  const start = jsonEnd + 8 + view.byteOffset;
  const end = start + view.byteLength;
  const topology = JSON.parse(changed.toString("utf8", start, end));
  topology.edges[0].curve.origin[0] += 1;
  const replacement = JSON.stringify(topology);
  assert.ok(Buffer.byteLength(replacement) <= view.byteLength);
  changed.fill(32, start, end);
  changed.write(replacement, start, view.byteLength, "utf8");
  assert.throws(() => verifyExactSimplexBrepLines(changed, manifest, jsonEnd + 8, expected), /endpoint/);
}
console.log("Native tetrahedron accepted and linework aliasing and endpoint drift refused");
