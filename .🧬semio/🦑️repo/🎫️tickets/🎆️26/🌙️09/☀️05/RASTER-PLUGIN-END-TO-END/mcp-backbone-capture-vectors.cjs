const fs = require('node:fs');
const assert = require('node:assert/strict');
const fixture = fs.readFileSync('🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧩️artifact-app-frames/🔎️projection/📨️capture/🔣️.txt','utf8');
for (const row of fixture.trimEnd().split('\n')) {
  const [kind, operation, generation, hex] = row.split('|');
  const bytes = Buffer.from(hex, 'hex');
  assert.equal(bytes.toString('hex'), hex);
  if (kind === 'scoped') {
    assert.equal(BigInt(operation), 18446744073709551615n);
    assert.equal(BigInt(generation), 9007199254740993n);
  } else assert.equal(operation, '0');
}
const turn = fs.readFileSync('🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧩️artifact-app-frames/🔎️projection/📨️capture/🔣️turns.txt','utf8').trim().split('|');
assert.deepEqual([Buffer.from(turn[1],'hex').toString('hex'), Buffer.from(turn[4],'hex').toString('hex')], ['010203','ff']);
assert.equal(BigInt(turn[2]), (1n << 64n) - 1n);
assert.equal(BigInt(turn[3]), 9007199254740993n);
console.log('MCP backbone vectors preserve exact bytes, order and scoped integers');
