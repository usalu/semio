const fs = require('node:fs');
const assert = require('node:assert/strict');
const THREE = require('three');

const fixture = JSON.parse(fs.readFileSync('🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧬️component-preview/📐️normal-patches/🔣️.json', 'utf8'));
const positions = [...fixture.positions];
for (const index of fixture.selected) for (let axis = 0; axis < 3; axis++) positions[index * 3 + axis] += fixture.translation[axis];
const geometry = new THREE.BufferGeometry();
geometry.setAttribute('position', new THREE.Float32BufferAttribute(positions, 3));
geometry.setIndex(fixture.indices);
geometry.computeVertexNormals();
const actual = fixture.expectedVertices.flatMap(index => [0, 1, 2].map(axis => geometry.attributes.normal.array[index * 3 + axis]));
const normal = 1 / Math.sqrt(5);
const expected = [0, 0, -1, normal, 0, -2 * normal, 0, 0, -1];
for (let index = 0; index < expected.length; index++) assert.ok(Math.abs(actual[index] - expected[index]) < 1e-5);
assert.deepEqual(fixture.expectedVertices.flatMap(index => positions.slice(index * 3, index * 3 + 3)), [1, 2, 0, 1, 0, 0, 0, 1, 0]);
console.log('Three.js sparse positions and normals match the identity-model regression.');
