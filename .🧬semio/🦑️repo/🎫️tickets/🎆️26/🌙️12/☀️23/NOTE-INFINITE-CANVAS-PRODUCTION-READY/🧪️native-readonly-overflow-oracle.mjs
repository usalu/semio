import { readFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { strict as assert } from 'node:assert';

const require = createRequire(process.cwd() + '/package.json');
const clamp = require('lodash/clamp');
const law = JSON.parse(await readFile(new URL('./🧫️native-readonly-overflow.json', import.meta.url), 'utf8'));
let offset = 0;
for (const step of law.steps) {
  const live = !step.retired && !step.viewer && (step.documentRevision ?? law.focus.paintRevision) === law.focus.paintRevision;
  if (live) offset = clamp(offset + (step.key === 'PageDown' ? 1 : -1) * law.focus.overflow[0].page, 0, law.focus.overflow[0].maximum);
  assert.equal(live, step.consumed);
  assert.equal(offset, step.offset);
}
assert.deepEqual(law.domainEvents, []);
console.log('readonly overflow neutral oracle: passed');
