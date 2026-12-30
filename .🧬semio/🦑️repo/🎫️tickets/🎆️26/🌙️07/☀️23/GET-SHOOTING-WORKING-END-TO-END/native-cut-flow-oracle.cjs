const THREE = require("three");
const assert = require("node:assert/strict");
const law = require(process.cwd() + "/" + "🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🧪️tests/🧫️fixtures/🛠️modeling/➖️convex-difference.json");
const low = law.left[0], high = law.left[1], cutter = law.cases[0].right;
assert(cutter[0][0] > low[0] && cutter[0][0] < high[0]);
for (let i = 1; i < 3; i++) assert(cutter[0][i] <= low[i] && cutter[1][i] >= high[i]);
const size = [cutter[0][0]-low[0], high[1]-low[1], high[2]-low[2]];
const mesh = new THREE.BoxGeometry(...size).toNonIndexed();
const p = mesh.getAttribute("position");
let area = 0, volume = 0;
for (let i = 0; i < p.count; i += 3) {
  const a = new THREE.Vector3().fromBufferAttribute(p, i);
  const b = new THREE.Vector3().fromBufferAttribute(p, i+1);
  const c = new THREE.Vector3().fromBufferAttribute(p, i+2);
  area += new THREE.Triangle(a,b,c).getArea();
  volume += a.dot(b.clone().cross(c))/6;
}
assert.equal(area, law.cases[0].area);
assert(Math.abs(Math.abs(volume)-law.cases[0].volume) < 1e-10);
console.log(JSON.stringify({area, volume: Math.abs(volume)}));
