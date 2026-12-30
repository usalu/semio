const fs = require('node:fs');
const assert = require('node:assert/strict');
const { intersection } = require('lodash');
const path = '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render/📥️staging/🪟️projections/🧪️tests/📌️scoped.csv';
for (const line of fs.readFileSync(path, 'utf8').trim().split('\n').slice(1)) {
  const [pending, cancelled, capacity, existing, admitted, acknowledged, output] = line.split(',');
  const queued = existing === 'empty' ? [] : [existing];
  const covered = intersection(queued, ['panel', 'full']).length > 0;
  const canAdmit = pending !== 'true' || (cancelled !== 'true' && (covered || queued.length < Number(capacity)));
  const canAcknowledge = pending === 'true' && canAdmit;
  assert.equal(canAdmit, admitted === 'true', line);
  assert.equal(canAcknowledge, acknowledged === 'true', line);
  assert.equal(queued[0] ?? (canAcknowledge ? 'panel' : 'empty'), output, line);
}
console.log('Scoped refresh fixture: all independent lodash oracle cases passed.');
