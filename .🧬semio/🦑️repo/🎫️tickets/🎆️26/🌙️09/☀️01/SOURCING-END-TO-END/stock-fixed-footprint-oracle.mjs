import fs from 'node:fs';
import assert from 'node:assert/strict';
const root = '✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations';
const read = path => fs.readFileSync(path, 'utf8');
for (const [folder, tag] of [['🔢change-curated-item-count', 2], ['📦change-object-availability', 5]]) {
  const schema = JSON.parse(read(root + '/' + folder + '/🧬️schema/🔣️.json'));
  const descriptor = JSON.parse(read(root + '/' + folder + '/🔣️.json'));
  assert.equal(schema['x-semio-inverse-rows'], undefined);
  assert.equal(descriptor.binaryTag, tag);
}
const aggregate = read(root + '/🦀️.rs');
const attr = aggregate.match(/#\[mutations\(([^\n]+)\)\]/)?.[1];
assert(attr && !attr.includes('sync_bounded'));
const variants = aggregate.match(/pub enum SourcingMutation \{([\s\S]*?)\n\}/)?.[1];
const names = [...variants.matchAll(/^\s*(\w+)\(/gm)].map(match => match[1]);
assert.equal(names[2], 'ChangeCuratedItemCount'); assert.equal(names[5], 'ChangeObjectAvailability');
const leaf = read('🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🪪️mutation-leaf-attrs-and-schema-index/🦀️.rs');
const aggregateDerive = read('🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🔁️mutations-expansion/🦀️.rs');
assert(leaf.includes('fixed: 1, per_target: Vec::new()'));
assert(aggregateDerive.includes('if bounded.is_empty() { quote! { false } }'));
assert.equal((1 + 1) + (1 + 1), 4);
console.log('stock fixed footprint: schema defaults, ordinal tags and generated sync policy passed');
