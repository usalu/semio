import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { NodeIO } from "@gltf-transform/core";
import validator from "gltf-validator";

const bytes = await readFile(process.argv[2]);
const verdict = await validator.validateBytes(new Uint8Array(bytes), { maxIssues: 100 });
const document = await new NodeIO().readBinary(new Uint8Array(bytes));
const primitives = document.getRoot().listMeshes().flatMap(mesh => mesh.listPrimitives());
assert.equal(primitives.length, 1);
const primitive = primitives[0];
assert.equal(primitive.getAttribute("POSITION").getCount(), 80320);
assert.equal(primitive.getIndices().getCount() / 3, 159500);
assert.equal(primitive.getAttribute("NORMAL"), null);
console.log(JSON.stringify({ sha256: createHash("sha256").update(bytes).digest("hex"), bytes: bytes.length, vertices: 80320, triangles: 159500, validator: verdict.issues }));
assert.equal(verdict.issues.numErrors, 0, "glTF validator reports errors");
