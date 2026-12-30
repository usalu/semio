import { readFileSync } from 'node:fs';
import { strict as assert } from 'node:assert';
import { applyResolved } from './replace-resolved-model.mjs';
const cases=JSON.parse(readFileSync(new URL('./replace-resolved-vectors.json',import.meta.url))).cases;
for(const c of cases){const before=structuredClone(c.state);assert.deepEqual(applyResolved(c.state,c.plan),c.expected,c.name);assert.deepEqual(c.state,before,c.name+' no partial writes');}
console.log(cases.length+' resolved replace cases passed');
