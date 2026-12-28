import { readFileSync } from 'node:fs';
import _ from 'lodash';
import { strict as assert } from 'node:assert';
const cases=JSON.parse(readFileSync("/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/🧪️tests/reference-cursor-cases.json",'utf8')).cases;
for (const row of cases) {
  const run=_.takeWhile([...Buffer.from(row.source)], b => b < 32 || b === 127 || (b >= 48 && b <= 57));
  let digits=''; let value=0n; let offset=0; let refused=false;
  for (const byte of run) {
    offset++;
    if (byte < 32 || byte === 127) continue;
    const next=BigInt(digits + String.fromCharCode(byte));
    if (next > 18446744073709551615n) { refused=true; break; }
    digits += String.fromCharCode(byte); value=next;
  }
  assert.deepEqual({offset,count:digits.length,id:String(value),refused},{offset:row.offset,count:row.count,id:row.id,refused:row.refused});
}
console.log('reference cursor vectors:', cases.length, 'passed');
