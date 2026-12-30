const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const protobuf = require('protobufjs');
const fixture = JSON.parse(fs.readFileSync(path.join(__dirname, 'typed-proxy-graphics.json'), 'utf8'));
const fields = fixture.schemaParity.fields;
const message = protobuf.parse('syntax = "proto3"; message DwgEntityCommon { '+fields.map(([name, tag, type]) => type+' '+name+' = '+tag+';').join(' ')+' }', {keepCase: true}).root.lookupType('DwgEntityCommon');
for (const test of fixture.schemaParity.wireCases) {
  const sample = fixture.cases.find(item => item.id === test.id);
  const input = sample.graphic === null ? {} : {graphic: Uint8Array.from(sample.graphic)};
  const wire = message.encode(message.create(input)).finish();
  assert.equal(Buffer.from(wire).toString('hex'), test.hex, test.id);
  const decoded = message.decode(wire);
  assert.equal(Object.hasOwn(decoded, 'graphic'), sample.graphic !== null, test.id);
  if (sample.graphic !== null) assert.deepEqual(Array.from(decoded.graphic), sample.graphic, test.id);
}
console.log('protobufjs optional bytes presence and exact wire cases passed');
if (process.argv.includes('--schema')) {
  const base = path.resolve(process.cwd(), '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/🧬️schema');
  for (const relative of ['🛰️.proto', '📸️snapshot/🛰️.proto', '🔺️diff/🛰️.proto']) {
    const source = fs.readFileSync(path.join(base, relative), 'utf8');
    const body = source.match(/message DwgEntityCommon\s*\{([^}]*)\}/)?.[1];
    assert.ok(body, relative);
    for (const [name, tag, type] of fields) assert.match(body, new RegExp('\\b'+type+'\\s+'+name+'\\s*=\\s*'+tag+'\\s*;'), relative+' '+name);
  }
  console.log('all common schemas match the neutral fixture');
}
