import { readFile } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import assert from 'node:assert/strict';
import Ajv2020 from 'ajv/dist/2020.js';

const load = async name => JSON.parse(await readFile(new URL(name, import.meta.url), 'utf8'));
const law = await load('./guarded-stage-cut-cases.json');
const schema = await load('./guarded-stage-cut.schema.json');
const validate = new Ajv2020({strict: true}).compile(schema);
const digest = value => createHash('sha256').update(value).digest('hex');
const canonical = rows => Object.entries(rows).sort(([a],[b]) => a < b ? -1 : a > b ? 1 : 0).map(([path, value]) => JSON.stringify([path, digest(value)])).join('\n') + '\n';
const compose = (base, scenario) => {
  const rows = {...base}, seen = new Set();
  if (scenario.destination === 'ordinary') return null;
  for (const change of scenario.changes) {
    const parts = change.path.split('/');
    if (parts.some(p => !p || p === '.' || p === '..') || change.path.startsWith('/') || parts[0] === '.cache' || seen.has(change.path)) return null;
    seen.add(change.path);
    const existing = Object.hasOwn(rows, change.path) ? rows[change.path] : null;
    if (existing !== change.base) return null;
    if (change.op === 'write' && typeof change.after === 'string') rows[change.path] = change.after;
    else if (change.op === 'delete' && change.base !== null && change.after === null) delete rows[change.path];
    else return null;
  }
  return rows;
};
for (const scenario of law.cases) {
  const actual = compose(law.base, scenario);
  if (scenario.expected === 'refuse') { assert.equal(actual, null, scenario.id); continue; }
  assert.deepEqual(actual, scenario.rows, scenario.id);
  const entries = scenario.changes.map(c => ({path:c.path, op:c.op, base:c.base === null ? null : digest(c.base), after:c.after === null ? null : digest(c.after), ...(c.op === 'write' ? {bytes:Buffer.byteLength(c.after), executable:false} : {})}));
  const receipt = {version:1, workspace:'/workspace', stageDigest:digest(JSON.stringify(entries)), baseCutDigest:digest(canonical(law.base)), cutDigest:digest(canonical(actual)), selection:{variant:'s',renderer:'react',profile:'prototype',component:'draw'}, entries};
  assert.ok(validate(receipt), JSON.stringify(validate.errors));
  assert.notEqual(receipt.cutDigest, receipt.baseCutDigest);
  assert.equal(validate({...receipt, cutDigest:'not-a-sha'}), false);
  assert.equal(validate({...receipt, extra:true}), false);
}
console.log('Guarded stage cut fixture: ' + law.cases.length + ' cases passed');
