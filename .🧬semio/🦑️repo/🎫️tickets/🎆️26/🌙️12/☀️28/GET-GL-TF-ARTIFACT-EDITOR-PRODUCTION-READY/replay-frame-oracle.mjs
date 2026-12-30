import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import protobuf from 'protobufjs';

const fixture = JSON.parse(readFileSync('🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️backbone/replay-frame.json', 'utf8'));
const prefix = Buffer.from([1, 1, 0, 1, 0, 8]);
function extent(wire) {
  if (wire.length < prefix.length || !wire.subarray(0, prefix.length).equals(prefix)) return null;
  const reader = protobuf.Reader.create(wire.subarray(prefix.length));
  let length;
  try { length = reader.uint32(); } catch { return null; }
  const encoded = protobuf.Writer.create().uint32(length).finish();
  if (reader.pos > 4 || !Buffer.from(encoded).equals(wire.subarray(prefix.length, prefix.length + reader.pos))) return null;
  const start = prefix.length + reader.pos;
  return wire.length - start === length ? start : null;
}
for (const row of fixture.cases) {
  assert.match(row.wire, /^(?:[0-9a-f]{2})*$/);
  assert.equal(extent(Buffer.from(row.wire, 'hex')), row.start, row.id);
}
console.log(`protobufjs verified ${fixture.cases.length} canonical, truncated, overlong and extent cases`);
