import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import { TextDecoder } from 'node:util';
const file = '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/🪪️stream-roles/🔣️name-index-vectors.txt';
const names = new Set();
const decoder = new TextDecoder('utf-8', { fatal: true, ignoreBOM: true });
let count = 0;
for (const line of readFileSync(file, 'utf8').trim().split('\n')) {
  const [hex, expected] = line.split('|');
  let actual;
  try { const name = decoder.decode(Buffer.from(hex, 'hex')); actual = names.has(name) ? 'duplicate' : 'added'; names.add(name); }
  catch { actual = 'invalid'; }
  assert.equal(actual, expected, hex); count++;
}
console.log(`Node TextDecoder and Set validated ${count} name-index vectors`);
