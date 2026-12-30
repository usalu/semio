import { readFile } from 'node:fs/promises';
import assert from 'node:assert/strict';
import { compareThumbnail } from './thumbnail-witness.mjs';
const cases = JSON.parse(await readFile(new URL('./thumbnail-witness-cases.json', import.meta.url)));
for (const item of cases) assert.equal(compareThumbnail(item.actual, item.expected), item.pass, item.name);
console.log(`${cases.length} thumbnail cases passed`);
