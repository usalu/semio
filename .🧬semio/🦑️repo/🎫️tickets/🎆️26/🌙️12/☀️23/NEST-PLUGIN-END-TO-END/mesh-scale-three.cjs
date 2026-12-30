const fs = require("node:fs");
const assert = require("node:assert/strict");
const THREE = require(process.cwd() + "/node_modules/three");
const f = JSON.parse(fs.readFileSync(process.argv[2], "utf8"));
const p = [];
for (let i = 0; i < f.positions.length; i += 3) p.push(new THREE.Vector3(...f.positions.slice(i, i + 3)));
const anchor = new THREE.Box3().setFromPoints(p).min;
const scaled = p.map(v => v.clone().sub(anchor).multiply(new THREE.Vector3(...f.scale)).add(anchor));
assert.deepEqual(scaled.map(v => v.toArray()), f.vertices);
const box = new THREE.Box3().setFromPoints(scaled);
assert.deepEqual([box.min.toArray(), box.max.toArray()], f.bounds);
let six = 0;
for (let i = 0; i < f.indices.length; i += 3) { const [a, b, c] = f.indices.slice(i, i + 3).map(j => scaled[j]); six += a.dot(b.clone().cross(c)); }
assert.equal(Math.abs(six / 6), f.volume);
console.log("three.js mesh scale fixture passed");
