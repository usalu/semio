import assert from "node:assert/strict";
import { resolve } from "node:path";
const { createRigLaneReader, readRigLane } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/🧬️lane/🟦️.ts"));

const keys = 65_536;
const revisions = 24;
const encode = (buffer: Float32Array) => ({ f32: Buffer.from(buffer.buffer).toString("base64") });
const samples = { times: encode(Float32Array.from({ length: keys }, (_, at) => at)), values: encode(new Float32Array(keys * 3)) };
const scene = (x: number) => JSON.stringify({
  nodes: [{ parent: -1, translation: [x, 0, 0] }],
  clips: [{ channels: [{ node: 0, path: "translation", interpolation: "LINEAR", ...samples }] }],
});
const inputs = [0, 1, 2, 3].map(scene);
const measure = (read: typeof readRigLane) => {
  read(inputs[0]);
  const start = performance.now();
  for (let turn = 0; turn < revisions; turn++) {
    const lane = read(inputs[turn % inputs.length]).lane;
    assert.equal(lane.nodes[0].translation[0], turn % inputs.length);
    assert.equal(lane.clips[0].channels[0].times.at(-1), keys - 1);
  }
  return Number((performance.now() - start).toFixed(2));
};
const directMs = [], reuseMs = [];
for (let trial = 0; trial < 3; trial++) {
  if (trial % 2 === 0) {
    directMs.push(measure(readRigLane));
    reuseMs.push(measure(createRigLaneReader()));
  } else {
    reuseMs.push(measure(createRigLaneReader()));
    directMs.push(measure(readRigLane));
  }
}
console.log(JSON.stringify({ keys, revisions, rigBytes: Buffer.byteLength(inputs[0]!), directMs, reuseMs }));
