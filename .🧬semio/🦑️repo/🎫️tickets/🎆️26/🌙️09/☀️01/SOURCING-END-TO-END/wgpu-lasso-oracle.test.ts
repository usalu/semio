import { strict as assert } from "node:assert";
import { test } from "bun:test";
import { lassoWitness } from "./wgpu-lasso-oracle";

const scene = {
  rect: [10, 20, 800, 600] as const,
  liveCamera: { position: [0, 0, 10], target: [0, 0, 0], up: [0, 1, 0], fov: 90, projection: { mode: { kind: "perspective" } }, viewport: [10, 20, 800, 600] },
  meshes: [{ id: "cube", bboxMin: [-0.5, -0.5, -0.5], bboxMax: [0.5, 0.5, 0.5] }],
  instances: [{ meshId: "cube", interactionId: "a", position: [-2, 0, 0] }, { meshId: "cube", interactionId: "b", position: [2, 0, 0] }],
};
test("isolates transformed bounds using the shared concave gesture", () => {
  const witness = lassoWitness(scene);
  assert.deepEqual(witness.ids, ["a"]);
  assert.equal(witness.points.length, 7);
  assert.ok(witness.bounds.a.maxX < witness.bounds.b.minX);
  assert.ok(Math.abs((witness.bounds.a.minX + witness.bounds.a.maxX) / 2 - 349.85) < 1);
  const rotated = lassoWitness({ ...scene, instances: [{ ...scene.instances[0]!, rotation: [0, 0, Math.SQRT1_2, Math.SQRT1_2], scale: [2, 1, 1] }, scene.instances[1]!] });
  assert.ok(rotated.bounds.a.maxY - rotated.bounds.a.minY > witness.bounds.a.maxY - witness.bounds.a.minY);
});
test("rejects overlap and unsupported projection", () => {
  assert.throws(() => lassoWitness({ ...scene, instances: [scene.instances[0]!, { ...scene.instances[1]!, position: [-2, 0, 0] }] }), /isolat/);
  assert.throws(() => lassoWitness({ ...scene, meshes: [] }), /Missing mesh bounds/);
  assert.throws(() => lassoWitness({ ...scene, liveCamera: { ...scene.liveCamera, projection: { mode: { kind: "orthographic" } } } }), /perspective/);
});
