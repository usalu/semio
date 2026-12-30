import assert from "node:assert/strict";
import { test } from "node:test";
import { NodeIO } from "@gltf-transform/core";
import { placementFixture } from "./pages-placement-sample.mjs";

test("placement fixture is a valid GLB containing the authored triangle", async () => {
  const { bytes, name, mediaType } = placementFixture();
  assert.equal(name, "placement.glb");
  assert.equal(mediaType, "model/gltf-binary");
  assert.equal(bytes.readUInt32LE(0), 0x46546c67);
  assert.equal(bytes.readUInt32LE(4), 2);
  assert.equal(bytes.readUInt32LE(8), bytes.length);
  const jsonLength = bytes.readUInt32LE(12);
  assert.equal(jsonLength % 4, 0);
  assert.equal(bytes.readUInt32LE(16), 0x4e4f534a);
  const binaryHeader = 20 + jsonLength;
  assert.equal(bytes.readUInt32LE(binaryHeader), 36);
  assert.equal(bytes.readUInt32LE(binaryHeader + 4), 0x004e4942);
  assert.equal(binaryHeader + 8 + 36, bytes.length);

  const document = await new NodeIO().readBinary(bytes);
  const root = document.getRoot();
  assert.equal(root.listScenes().length, 1);
  assert.equal(root.listMeshes().length, 1);
  const primitive = root.listMeshes()[0].listPrimitives()[0];
  assert.equal(primitive.getMode(), 4);
  const actual = primitive.getAttribute("POSITION").getArray();
  const expected = [-0.4, -0.3, 0, 0.6, -0.2, 0, -0.2, 0.7, 0];
  assert.equal(actual.length, expected.length);
  expected.forEach((value, index) => assert.ok(Math.abs(actual[index] - value) < 1e-6));
  const material = primitive.getMaterial();
  assert.deepEqual(material.getBaseColorFactor(), [1, 0, 1, 1]);
  assert.equal(material.getDoubleSided(), true);
  assert.equal(material.getMetallicFactor(), 0);
  assert.equal(material.getRoughnessFactor(), 1);
});
