import { readFile } from 'node:fs/promises';
import assert from 'node:assert/strict';
import { measure, compare } from './startup-compare.mjs';
const {proof,cases} = JSON.parse(await readFile(new URL('./startup-compare-vectors.json', import.meta.url)));
for (const row of cases) { if (row.valid) assert.deepEqual(measure(row.journey,proof),{bootMs:10,openedMs:25,bootBytes:100,openedBytes:100}); else assert.throws(() => measure(row.journey,proof), row.id); }
assert.deepEqual(compare({bootMs:11},{bootMs:10}),{bootMs:{baseline:10,candidate:11,delta:1}});
console.log('startup compare vectors:', cases.length);
