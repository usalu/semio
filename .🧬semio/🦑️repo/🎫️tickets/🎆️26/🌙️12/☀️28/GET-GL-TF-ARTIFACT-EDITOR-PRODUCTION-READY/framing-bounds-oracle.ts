import assert from "node:assert/strict";
import { getBounds, NodeIO } from "@gltf-transform/core";
import { ALL_EXTENSIONS } from "@gltf-transform/extensions";

const fixturePath = process.argv[2];
assert.ok(fixturePath);
const fixture = await Bun.file(fixturePath).json();
const doc = await new NodeIO().registerExtensions(ALL_EXTENSIONS).readJSON({ json: fixture.document, resources: {} });
const scene = doc.getRoot().getDefaultScene();
assert.ok(scene);
const { min, max } = getBounds(scene);
const bounds = [[min[0], -max[2], min[1]], [max[0], -min[2], max[1]]];
for (const corner of [0, 1]) {
  for (const axis of [0, 1, 2]) {
    assert.ok(Math.abs(bounds[corner][axis] - fixture.expected.bounds[corner][axis]) < 1e-4,
      `axis ${axis} at corner ${corner}: ${JSON.stringify(bounds)}; expected ${JSON.stringify(fixture.expected.bounds)}`);
  }
}
process.stdout.write(`glTF Transform default scene bounds ${JSON.stringify(bounds)}\n`);
