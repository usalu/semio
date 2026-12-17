import { readFileSync, existsSync } from 'node:fs';
import { strict as assert } from 'node:assert';
import { join } from 'node:path';
const base = '✏️s/🔌️plugins/📐️cad';
const matrix = JSON.parse(readFileSync(join(base, '🧪️tests/⏪️time-travel/🧫️witness/🔣️.json')));
assert.deepEqual(matrix.locales, ['en', 'de']);
assert.equal(matrix.families.length, 4);
for (const family of matrix.families) {
  const path = join(base, matrix.assetRoot, family.asset);
  assert.ok(existsSync(path), path);
  const asset = JSON.parse(readFileSync(path));
  assert.equal(asset.id, family.id);
  for (const locale of matrix.locales) assert.ok(asset.label.native[locale]?.length, `${path}: ${locale}`);
  assert.ok(family.steps.some(step => 'pick' in step), family.id);
  if (family.outcome === 'pose') assert.ok(family.preSelect?.length, family.id);
  console.log(`${family.id}: asset and bilingual labels present`);
}
const catalog = JSON.parse(readFileSync('✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🚀️playgrounds.json'));
assert.deepEqual(catalog.find(playground => playground.variant === matrix.variant)?.ports, matrix.ports);
console.log(`catalog ports: react ${matrix.ports.react}, wgpu ${matrix.ports.wgpu}`);
