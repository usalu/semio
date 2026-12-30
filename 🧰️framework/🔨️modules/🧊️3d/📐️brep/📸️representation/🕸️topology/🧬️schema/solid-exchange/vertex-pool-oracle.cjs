const assert = require('node:assert/strict');
const fs = require('node:fs');
const Ajv = require('ajv');
const THREE = require('three');
const schema = require('./schema.json');
const validVertex = new Ajv({allErrors:true}).compile(schema.definitions.vertex);
function valid(vertices, size) {
  if (!Array.isArray(vertices) || vertices.length !== 8 || !vertices.every(v => validVertex(v) && v.position.every(Number.isFinite) && Number.isFinite(v.tolerance) && BigInt(v.label) <= 18446744073709551615n)) return false;
  if (new Set(vertices.map(v => v.label)).size !== 8 || new Set(vertices.map(v => v.position.join(','))).size !== 8) return false;
  const box = new THREE.Box3().setFromPoints(vertices.map(v => new THREE.Vector3(...v.position)));
  return box.min.equals(new THREE.Vector3(0,0,0)) && box.max.equals(new THREE.Vector3(...size)) && vertices.every(v => v.position.every((x,i) => x === 0 || x === size[i]));
}
const fixture = require('./unit-cube.json');
assert.ok(valid(fixture.vertices,[1,1,1]));
for (const mutate of [v => v[0].label='01', v => v[0].position[0]=0.5, v => v[0].label=v[1].label, v => v[0].tolerance=-1]) {
  const bad=structuredClone(fixture.vertices); mutate(bad); assert.equal(valid(bad,[1,1,1]),false);
}
if (process.argv[2]) {
  const prefix=fs.readFileSync(process.argv[2],'utf8');
  const payload=JSON.parse(prefix);
  const size=process.argv.slice(3).map(Number);
  assert.equal(payload.format,'SEMIO_brep'); assert.equal(payload.version,2); assert.equal(size.length,3); assert.ok(valid(payload.vertices,size));
}
console.log('vertex pool oracle: schema and Three.js box checks passed');
