const assert = require('node:assert/strict');
const { readFileSync } = require('node:fs');
const fc = require('fast-check');
const _ = require('lodash');
const law = JSON.parse(readFileSync('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🖋️ink-canvas-surface/⌨️entry-filter.json', 'utf8'));
const project = windows => _.flatMap(windows, window => _.filter(window.nodes, node => node.kind === 'ink' && node.eligible).map(node => node.id));
const original = (dock, windows) => _.flatMap(dock, owner => project(_.filter(windows, window => window.visible && window.owner === owner)));
const filtered = (dock, windows) => {
  const candidates = _.filter(windows, window => window.visible && dock.includes(window.owner) && window.nodes.some(node => node.kind === 'ink'));
  return _.flatMap(dock, owner => project(_.filter(candidates, window => window.owner === owner)));
};
assert.deepEqual(original(law.dock, law.windows), law.expected);
assert.deepEqual(filtered(law.dock, law.windows), law.expected);
const owner = fc.constantFrom('canvas', 'other', 'foreign');
const node = fc.record({ id: fc.string({ maxLength: 8 }), kind: fc.constantFrom('ink', 'button'), eligible: fc.boolean() });
const window = fc.record({ owner, visible: fc.boolean(), nodes: fc.array(node, { maxLength: 8 }) });
fc.assert(fc.property(fc.array(owner, { maxLength: 6 }), fc.array(window, { maxLength: 12 }), (dock, windows) => {
  assert.deepEqual(filtered(dock, windows), original(dock, windows));
}), { seed: 20261228, numRuns: 1000 });
process.stdout.write('accepted-window model: fixture and 1000 cases passed\n');
