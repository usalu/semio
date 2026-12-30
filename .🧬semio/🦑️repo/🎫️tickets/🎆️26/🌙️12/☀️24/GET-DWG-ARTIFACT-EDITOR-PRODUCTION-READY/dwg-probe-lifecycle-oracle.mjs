import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
const cases=JSON.parse(await readFile(new URL('./dwg-probe-lifecycle-cases.json',import.meta.url)));
for(const c of cases){const refusal={equal:'ArchiveAuthorityUnavailable',different:'PayloadMismatch',cancel:'Cancelled'}[c.result];assert.equal(c.refusal,refusal);assert.deepEqual(c.close,['comparison','input','source','issuer','factory']);}
console.log('probe neutral lifecycle cases pass');
