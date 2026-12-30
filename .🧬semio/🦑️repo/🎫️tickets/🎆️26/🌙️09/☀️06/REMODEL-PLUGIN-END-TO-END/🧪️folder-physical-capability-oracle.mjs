import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { DatabaseSync } from 'node:sqlite';

const require = createRequire(process.cwd() + '/package.json');
const Ajv = require('ajv');
const schema = JSON.parse(await readFile(new URL('./🧫️folder-physical-capability.schema.json', import.meta.url)));
const cases = JSON.parse(await readFile(new URL('./🧫️folder-physical-capability.cases.json', import.meta.url)));
const validate = new Ajv().compile(schema);
assert.ok(validate(cases), JSON.stringify(validate.errors));
const db = new DatabaseSync(':memory:');
const decide = db.prepare(`SELECT CASE
  WHEN NOT :source OR :issued_generation <> :presented_generation OR :issued_owner <> :presented_owner THEN 'deny'
  WHEN :action = 'reserve' AND (:held > :pool OR :request > :pool - :held OR :request = 0) THEN 'deny'
  WHEN :action = 'release' AND NOT :retired THEN 'deny'
  ELSE 'allow' END AS result`);
for (const c of cases) {
  const actual = decide.get({ action: c.action, source: Number(c.sourceMatches), issued_generation: c.issuedGeneration, presented_generation: c.presentedGeneration, issued_owner: c.issuedOwner, presented_owner: c.presentedOwner, held: c.held, pool: c.pool, request: c.request, retired: Number(c.physicallyRetired) }).result;
  assert.equal(actual, c.expected, c.id);
}
db.close();
console.log(`Validated 12 physical-capability conformance cases against SQLite`);
