import { readFileSync } from 'node:fs';
import { strict as assert } from 'node:assert';
import { evaluate } from './ocr-terminal-model.mjs';
const vectors = JSON.parse(readFileSync(new URL('./ocr-terminal-cases.json', import.meta.url)));
for (const c of vectors.cases) { const result = evaluate(c.events); assert.equal(result.result, c.expected, c.name); assert.equal(result.offset, c.offset, c.name); }
console.log(vectors.cases.length + ' terminal model cases passed');
