import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFile } from 'node:fs/promises';

const path = '✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️export-tool-job/🔗️asset-source/📚️payload/🧪️tests/🔣️.json';
const fixture = JSON.parse(await readFile(path, 'utf8'));
const bytes = Buffer.from(Array.from({ length: fixture.length }, (_, i) => i % fixture.modulus));
assert.equal(createHash('sha256').update(bytes).digest('hex'), fixture.sha256);
const pages = [];
let start = 0;
for (const length of fixture.pageLengths) { pages.push(bytes.subarray(start, start + length)); start += length; }
assert.equal(start, bytes.length);
const pieces = [];
const steps = [];
let page = 0, base = 0, offset = 16380;
while (offset < 16400) {
  const current = pages[page];
  if (offset >= base + current.length) { base += current.length; page++; steps.push(0); continue; }
  const part = current.subarray(offset - base, offset - base + Math.min(current.length - (offset - base), 16400 - offset));
  pieces.push(part); steps.push(part.length); offset += part.length;
}
assert.deepEqual(steps, fixture.crossPageSteps);
assert.equal(Buffer.concat(pieces).toString('hex'), fixture.crossPageHex);
console.log('payload range oracle passed');
