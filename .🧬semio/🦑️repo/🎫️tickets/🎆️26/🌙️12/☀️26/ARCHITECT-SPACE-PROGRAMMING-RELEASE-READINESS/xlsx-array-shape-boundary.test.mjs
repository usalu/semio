import { readFile, stat } from 'node:fs/promises';
import assert from 'node:assert/strict';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, '../../../../../../..');
const fixture = JSON.parse(await readFile(path.join(here, 'xlsx-array-shape-boundary.json'), 'utf8'));
const manifest = await readFile(path.join(root, fixture.manifest), 'utf8');
assert.ok(manifest.includes('name = "' + fixture.owner + '"'));
let bytes = 0, lines = 0;
for (const name of fixture.files) { const file = path.join(root, fixture.root, name); bytes += (await stat(file)).size; lines += (await readFile(file, 'utf8')).split('\n').length; }
assert.ok(bytes <= fixture.limitBytes);
assert.ok(lines <= fixture.maxLines);
assert.ok(fixture.files.length <= fixture.maxFiles);
const source = await readFile(path.join(root, fixture.root, 'shape.rs'), 'utf8');
for (const name of fixture.contract) assert.ok(source.includes('fn ' + name + '('), name);
console.log('array shape: ' + bytes + ' bytes, ' + fixture.files.length + ' files, ' + lines + ' lines');
