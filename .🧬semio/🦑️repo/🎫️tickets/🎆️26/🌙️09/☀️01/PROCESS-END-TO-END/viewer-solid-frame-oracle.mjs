import { readFileSync } from 'node:fs';
import { Box3, Vector3 } from 'three';
import { strict as assert } from 'node:assert';
const fixture = JSON.parse(readFileSync("/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🪚️workpiece/🧪️tests/🔬️unit/solid-frame.json", 'utf8'));
const center = new Vector3(...fixture.position);
const box = new Box3().setFromCenterAndSize(center, new Vector3(...fixture.size));
assert.deepEqual(box.min.toArray(), fixture.minimum);
assert.deepEqual(box.max.toArray(), fixture.maximum);
console.log('Three.js translated box bounds agree');
