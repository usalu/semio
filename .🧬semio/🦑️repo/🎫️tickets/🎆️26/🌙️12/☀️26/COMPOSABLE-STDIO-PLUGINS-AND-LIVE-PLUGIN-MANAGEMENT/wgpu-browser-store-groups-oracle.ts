import { strict as assert } from 'node:assert';
import { readFileSync } from 'node:fs';
const cases = JSON.parse(readFileSync(new URL('./wgpu-browser-store-groups.cases.json', import.meta.url), 'utf8'));
for (const test of cases) {
  const owners = new Map<string,string>(test.owners);
  const seen = new Set<string>();
  let valid = true;
  for (const [id, hash] of [...test.groups, ...test.failures]) {
    if (seen.has(id) || owners.get(id) !== hash) valid = false;
    seen.add(id);
  }
  if (seen.size !== owners.size) valid = false;
  assert.equal(valid, test.valid, test.name);
}
console.log(`Store group generation oracle: ${cases.length} cases passed`);
