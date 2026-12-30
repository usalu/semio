import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { DatabaseSync } from 'node:sqlite';

const require = createRequire(process.cwd() + '/package.json');
const Ajv = require('ajv');
const base = '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🪆️children/📥️staging/🧵️instance-root/';
const schema = JSON.parse(await readFile(base + '🧫️archive-frontier.schema.json'));
const cases = JSON.parse(await readFile(base + '🧫️archive-frontier.json'));
const validate = new Ajv().compile(schema);
assert.ok(validate(cases), JSON.stringify(validate.errors));
const db = new DatabaseSync(':memory:');
const match = db.prepare('select ?1 = ?2 and ?3 = ?4 and ?5 = ?6 and ?7 = ?8 as same');
for (const row of cases) {
  const a = row.before, b = row.after;
  const actual = match.get(a.revision, b.revision, a.generation, b.generation, a.children, b.children, a.incarnation, b.incarnation).same === 1;
  assert.equal(actual, row.same, row.name);
  const stages = db.prepare('select case when ?1 then 1 else 0 end as store_calls, ?1 and ?2 as accepted');
  const staleDuringMembers = stages.get(Number(actual), Number(actual));
  assert.equal(staleDuringMembers.store_calls, Number(row.same), row.name);
  assert.equal(staleDuringMembers.accepted, Number(row.same), row.name);
  const staleDuringCapture = stages.get(1, Number(actual));
  assert.equal(staleDuringCapture.store_calls, 1, row.name);
  assert.equal(staleDuringCapture.accepted, Number(row.same), row.name);
}
db.close();
console.log('Validated ' + cases.length + ' archive frontier cases against SQLite');
