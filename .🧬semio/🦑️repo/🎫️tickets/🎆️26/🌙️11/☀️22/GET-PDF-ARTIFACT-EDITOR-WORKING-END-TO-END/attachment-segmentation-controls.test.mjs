import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { createRequire } from 'node:module';
import { DatabaseSync } from 'node:sqlite';
const require = createRequire(import.meta.url);
const Ajv = require('ajv');
const sizes = [0, 1, 4095, 4096, 4097, 262144, 16777216];
const schema = { type: 'array', items: { type: 'integer', minimum: 0, maximum: 134217728 }, minItems: 7 };
assert.ok(new Ajv({ strict: false }).compile(schema)(sizes));
const db = new DatabaseSync(':memory:');
db.exec('create table sizes(n integer)');
for (const n of [...sizes, 134217728, 134217729]) db.prepare('insert into sizes values (?)').run(n);
assert.equal(db.prepare('select count(*) n from sizes where n <= 134217728').get().n, sizes.length + 1);
const digest = bytes => createHash('sha256').update(bytes).digest('hex');
for (const n of sizes) {
  const source = Buffer.allocUnsafe(n);
  for (let i = 0; i < n; i++) source[i] = (i * 17 + 3) & 255;
  const pages = [];
  for (let offset = 0; offset < n; offset += 4096) pages.push(Buffer.from(source.subarray(offset, Math.min(n, offset + 4096))));
  assert.equal(pages.reduce((sum, page) => sum + page.length, 0), n);
  assert.equal(digest(Buffer.concat(pages)), digest(source));
}
const select = (files, id) => files.filter(file => file.id === id);
const id = 'ä'.repeat(2048);
assert.equal(Buffer.byteLength(id), 4096);
assert.equal(select([{ id }, { id: id + 'x' }], id).length, 1);
assert.equal(select([{ id }, { id }], id).length, 2);
assert.equal(select([{ id }], id.slice(1)).length, 0);
console.log('Detached segmentation controls passed; no production producer was exercised');

// Detached model of funded UTF-8 prefixes; this is not the Rust producer.
for (const value of ['ä'.repeat(2048), '🧬'.repeat(1024), 'a🧬bäc']) {
  const input = Buffer.from(value);
  for (const grant of [8, 10, 32, 4096]) {
    let offset = 0;
    const pieces = [];
    while (offset < input.length) {
      let end = Math.min(input.length, offset + Math.floor(grant / 2));
      while (end > offset && end < input.length && (input[end] & 0xc0) === 0x80) end--;
      assert.ok(end > offset);
      pieces.push(input.subarray(offset, end));
      offset = end;
    }
    assert.equal(Buffer.concat(pieces).toString('utf8'), value);
  }
}

// Detached model of the rendered scope fence; row numbers never become selectors.
const rows = [{id: 'same'}, {id: 'other'}];
const original = {instance: 3, document: 'doc', revision: 'ab'.repeat(32), index: 0};
const resolve = (scope, files) => {
  if (scope.instance !== original.instance || scope.document !== original.document || scope.revision !== original.revision) return null;
  if (!Number.isSafeInteger(scope.index) || scope.index < 0 || scope.index >= files.length) return null;
  const id = files[scope.index].id;
  return id && Buffer.byteLength(id) <= 4096 && files.filter(file => file.id === id).length === 1 ? id : null;
};
assert.equal(resolve(original, rows), 'same');
for (const scope of [{...original, instance: 4}, {...original, document: 'other'}, {...original, revision: original.revision.slice(0, 16) + 'cd'.repeat(24)}, {...original, index: -1}, {...original, index: 0.5}]) assert.equal(resolve(scope, rows), null);
assert.equal(resolve(original, [{id: 'same'}, {id: 'same'}]), null);
assert.equal(resolve(original, [{id: 'ä'.repeat(2048)}]), 'ä'.repeat(2048));
assert.equal(resolve(original, [{id: 'ä'.repeat(2049)}]), null);
