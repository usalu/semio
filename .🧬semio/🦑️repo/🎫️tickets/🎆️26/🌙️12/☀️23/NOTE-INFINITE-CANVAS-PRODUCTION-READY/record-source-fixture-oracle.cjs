const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const root = path.resolve(__dirname, '../../../../../../..');
const relative = '🧰️framework/🔨️modules/🎒️pack/🌱️value/🛬️decode/📖️source/🧪️tests/🧫️fixtures/🔣️.json';
const law = JSON.parse(fs.readFileSync(path.join(root, relative), 'utf8'));
const source = law.source;
const prefix = Buffer.from(source.prefixHex, 'hex');
const body = Buffer.from(source.bodyHex, 'hex');
const suffix = Buffer.from(source.suffixHex, 'hex');
const bytes = Buffer.concat([prefix, body, suffix]);
assert.equal(body[0], 1);
const length = body[1];
assert.equal(length, Buffer.byteLength(law.expected.symbol));
for (const size of [1, 2, source.pageBytes, bytes.length]) {
  const pages = Array.from({length: Math.ceil(bytes.length / size)}, (_, i) => bytes.subarray(i * size, (i + 1) * size));
  const byteAt = i => pages[Math.floor(i / size)]?.[i % size];
  const range = Array.from({length: body.length}, (_, i) => byteAt(prefix.length + i));
  assert.deepEqual(Buffer.from(range), body);
  const decoder = new TextDecoder('utf-8', { fatal: true });
  let symbol = '';
  for (let i = 0; i < length; i++) symbol += decoder.decode(Uint8Array.of(byteAt(prefix.length + 2 + i)), {stream:true});
  symbol += decoder.decode();
  assert.equal(symbol, law.expected.symbol);
  assert.equal(byteAt(prefix.length + body.length - 1), law.expected.unsigned);
}
console.log('Validated record-body fixture range, Unicode and scalar across four page sizes');
