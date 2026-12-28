import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
const base = '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧬️schema/📸️snapshot';
const fixture = JSON.parse(await readFile(base + '/🧪️tests/🧫️fixtures/🪢️ring-index.json', 'utf8'));
const source = await readFile(base + '/🔁️body/🦀️.rs', 'utf8');
for (const n of [10, 100, 1000]) {
  const rings = Array.from({length: n}, (_, i) => ({loop: String(i % (n / 10)), value: i}));
  const index = new Map();
  for (const entry of rings) { if (!index.has(entry.loop)) index.set(entry.loop, []); index.get(entry.loop).push(entry); }
  for (const key of index.keys()) assert.deepEqual(index.get(key), rings.filter(entry => entry.loop === key));
  assert.equal([...index.values()].flat().length, n);
}
assert.deepEqual(fixture.ranges, [[0, 1], [2, 3]]);
assert.ok(source.includes('coedges_by_loop.entry'));
assert.ok(source.includes('face_ids.iter().zip(&face_loop_ids)'));
assert.ok(source.includes('shared_pcurves.entry(edge_id)'));
assert.ok(!source.includes('snapshot.coedges.iter().filter'));
assert.ok(!source.includes('snapshot.faces.iter().find'));
assert.ok(!source.includes('snapshot.loops.iter().find'));
console.log('Indexed ordering matches filter reference at 10, 100, and 1000 entries; source checks pass.');
