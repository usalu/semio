import { readFileSync } from 'node:fs';
import { strict as assert } from 'node:assert';
import { wholeRunHits } from './find-cross-run-model.mjs';
const cases=JSON.parse(readFileSync(new URL('./find-cross-run-vectors.json',import.meta.url))).cases;
for(const c of cases){const hits=wholeRunHits(c.ops,c.query);assert.deepEqual(hits.map(hit=>hit.map(x=>x.id)),c.hits,c.name);for(const h of hits)for(const fragment of h){const source=c.ops.find(op=>op.id===fragment.id);assert.deepEqual(fragment.rect,source.rect,c.name);assert.equal(fragment.start,0,c.name);assert.equal(fragment.end,[...source.text].length,c.name);}}
console.log(cases.length+' cross-run neutral cases passed');
