import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import base64 from 'base64-js';

const fixture = JSON.parse(readFileSync('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/📸️snapshot/🧳️snapshot-root/🌐️retained-uri/🧪️tests/uri-lens.json', 'utf8'));
for (const row of fixture.cases) {
  const bytes = Uint8Array.from(row.bytes);
  assert.equal(row.uri, `data:application/octet-stream;base64,${base64.fromByteArray(bytes)}`);
  assert.deepEqual([...base64.toByteArray(row.uri.split(',')[1])], row.bytes);
}
assert.ok(fixture.cases.some(row => row.declared !== row.bytes.length && row.bytes.length > 0));
assert.ok(fixture.cases.some(row => row.bytes.length === 0));
const throughput = JSON.parse(readFileSync('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🧵️json-source/🧪️tests/uri-throughput.json', 'utf8'));
const raw = Uint8Array.from(Array.from({length: throughput.repeat}, () => throughput.bytes).flat());
const encoded = base64.fromByteArray(raw);
assert.equal(encoded, throughput.encodedQuantum.repeat(throughput.repeat));
assert.deepEqual(base64.toByteArray(encoded), raw);
assert.ok(encoded.length > throughput.maximumTurnBytes);
console.log(`base64-js independently verified ${fixture.cases.length} retained URI vectors`);
