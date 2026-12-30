/** ⚡ Measures the actual React component staging owner on an indexed 100,000-vertex draw. */
import * as assert from "node:assert/strict";
import { BufferAttribute, BufferGeometry, Group, Mesh } from "@semio-tech/ui-react";
import { Matrix4, Quaternion, Vector3 } from "three";
import { bindWorldComponentVertices, createWorldComponentPreview } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧱️instance-layers/🧬️component-preview/🟦️.ts";

const count = 100_000;
const oriented = process.argv.includes("--scale");
const orientation = new Quaternion().setFromAxisAngle(new Vector3(1, 2, -3).normalize(), 0.6);
const geometry = new BufferGeometry();
const positions = new Float32Array(count * 3);
const indices = Uint32Array.from({ length: count - count % 3 }, (_, at) => at);
for (let index = 0; index < count; index += 1) {
  positions[index * 3] = Math.floor(index / 3) % 512 + Number(index % 3 === 1);
  positions[index * 3 + 1] = Math.floor(index / 1536) + Number(index % 3 === 2);
}
geometry.setAttribute("position", new BufferAttribute(positions, 3));
geometry.setIndex(new BufferAttribute(indices, 1));
geometry.computeVertexNormals();
bindWorldComponentVertices(geometry, Uint32Array.from({ length: count }, (_, at) => at));
const selected = Array.from({ length: 1_000 }, (_, at) => at * 100);
const root = new Group();
root.scale.set(-2, 1, 0.5);
const mesh = new Mesh(geometry);
root.add(mesh);
const preview = createWorldComponentPreview(selected);
try {
  const samples = [];
  for (const distance of [2, 5, 9]) {
    const start = performance.now(), before = mesh.geometry;
    const factor = 1 + distance / 10;
    const delta = oriented ? { kind: "scale", sx: factor, sy: 0.85, sz: 1.2 } as const
      : { kind: "translate", dx: distance, dy: 0, dz: 0 } as const;
    const job = preview.stage(root, delta, [0, 0, 0], oriented ? orientation.toArray() : undefined);
    let peak = 0, steps = 0;
    let result: IteratorResult<void, boolean>;
    do {
      const slice = performance.now();
      result = job.next();
      peak = Math.max(peak, performance.now() - slice);
      steps++;
      assert.equal(mesh.geometry, before);
    } while (!result.done);
    assert.ok(result.value && preview.canPresent());
    preview.present();
    const basis = new Matrix4().makeRotationFromQuaternion(orientation);
    const world = oriented ? basis.clone().multiply(new Matrix4().makeScale(factor, 0.85, 1.2)).multiply(basis.invert())
      : new Matrix4().makeTranslation(distance, 0, 0);
    const transform = root.matrixWorld.clone().invert().multiply(world).multiply(root.matrixWorld);
    for (const index of [0, 100, 99_900, 99_901]) {
      const expected = new Vector3().fromBufferAttribute(geometry.getAttribute("position"), index);
      if (selected.includes(index)) expected.applyMatrix4(transform);
      const actual = new Vector3().fromBufferAttribute(mesh.geometry.getAttribute("position"), index).toArray();
      for (const [axis, value] of expected.toArray().entries()) assert.ok(Math.abs(value - actual[axis]!) < 1e-4);
    }
    samples.push({ steps, elapsedMs: +(performance.now() - start).toFixed(2), peakSliceMs: +peak.toFixed(2) });
  }
  console.log(JSON.stringify({ vertices: count, selected: selected.length, mode: oriented ? "scale" : "translate", samples }));
} finally {
  preview.dispose();
  geometry.dispose();
}
