import { Database } from 'bun:sqlite';
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';

const path = '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/🚪️io/📥️import/🧱️records/📐️entities/proxy-boundaries.json';
const fixture = JSON.parse(readFileSync(path, 'utf8'));
const db = new Database(':memory:');
const number = db.query(`WITH RECURSIVE bits(i, value) AS (
  SELECT 0, 0 UNION ALL
  SELECT i + 1, value * 2 + CAST(substr(?1, ?2 + i + 1, 1) AS INTEGER)
  FROM bits WHERE i < ?3
) SELECT value FROM bits WHERE i = ?3`);
const integer = (bits, start, count) => number.get(bits, start, count).value;

for (const test of fixture.cases) {
  const flag = integer(test.bits, 0, 1);
  let end = 1;
  let graphic = null;
  if (flag) {
    const prefix = integer(test.bits, end, 3);
    end += 3;
    assert.ok(prefix <= 1, 'fixture uses only zero- and one-byte BLL lengths');
    const length = integer(test.bits, end, prefix * 8);
    end += prefix * 8;
    graphic = Array.from({ length }, (_, i) => integer(test.bits, end + i * 8, 8));
    end += length * 8;
  }
  assert.ok(end <= test.bits.length, `${test.id}: record must contain declared bytes`);
  assert.deepEqual(graphic, test.graphic, test.id);
  assert.equal(end <= test.mainEnd ? 'accept' : 'reject', test.result, test.id);
}
const binary = fixture.cases.find(test => test.id === 'exact-main-end');
assert.equal(integer(binary.bits, 1, 1), 0, 'old variable 3B reader stops at the first zero');
assert.equal(integer(binary.bits, 1, 3), 1, 'fixed three-bit BLL count');
console.log(`SQLite bit oracle: ${fixture.cases.length} cases passed`);
