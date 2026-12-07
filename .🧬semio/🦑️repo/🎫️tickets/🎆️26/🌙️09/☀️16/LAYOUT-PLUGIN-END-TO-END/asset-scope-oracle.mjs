import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFile } from 'node:fs/promises';

const path = '✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️export-tool-job/🔗️asset-source/🧭️coordinator/🧪️tests/🔣️.json';
const data = JSON.parse(await readFile(path, 'utf8'));
for (const source of data.sources) assert.equal(createHash('sha256').update(source.text).digest('hex'), source.sha256);
const parent = {}, provider = {}, held = {}, other = {};
const accepts = (p, r, s) => p === parent && r === provider && s === held;
assert.deepEqual({
  original: accepts(parent, provider, held),
  differentParent: accepts(other, provider, held),
  differentProvider: accepts(parent, other, held),
  differentReloan: accepts(parent, provider, other),
  sameHeldSourceAfterLinkChange: accepts(parent, provider, held),
}, data.scopedOwnerChecks);
console.log('asset scope oracle passed');
