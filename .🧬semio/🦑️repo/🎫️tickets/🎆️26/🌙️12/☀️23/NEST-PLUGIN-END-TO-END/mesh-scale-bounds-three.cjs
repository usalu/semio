const assert = require("node:assert/strict");
const THREE = require(process.cwd() + "/node_modules/three");
let seed = 42;
const random = () => ((seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296);
for (let run = 0; run < 1000; run++) {
  const points = Array.from({length: 16}, () => new THREE.Vector3(...Array.from({length: 3}, () => random() * 2000 - 1000)));
  const authored = new THREE.Box3().setFromPoints(points);
  const scale = [0.1 + random() * 4, 1, 0.1 + random() * 4];
  const lo = authored.min.toArray(), hi = authored.max.toArray();
  const fast = hi.map((value, i) => scale[i] === 1 ? value : lo[i] + (value - lo[i]) * scale[i]);
  const actual = points.map(p => { const v = p.toArray().map((value, i) => scale[i] === 1 ? value : lo[i] + (value - lo[i]) * scale[i]); return new THREE.Vector3(...v); });
  const box = new THREE.Box3().setFromPoints(actual);
  assert.deepEqual(box.min.toArray(), lo);
  assert.deepEqual(box.max.toArray(), fast);
}
console.log("three.js 1000 scaled bounds cases passed");
