const { readFileSync } = require('node:fs');
const { createRequire } = require('node:module');
const root = process.cwd();
const Decimal = createRequire(root + '/package.json')('decimal.js');
const base = root + '/✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any';
const cases = JSON.parse(readFileSync(base + '/✏️editor/🎭️modes/✏️edit/🪟️windows/🔢️grid/🧪️tests/🔬️unit/grid-expansion.json', 'utf8'));
const schema = JSON.parse(readFileSync(root + '/🧰️framework/🔨️modules/🖱️ui/🧬️contract/📏️budget/🧬️schema/🔣️.json', 'utf8')).const;
const budget = new Decimal(schema.documentNodes - 1 - schema.treeFixedHeadroom).times(schema.textMaxBytes - 3).times(1 + schema.fixedListItems).div(2).floor();
for (const row of cases) {
  const cost = new Decimal(1024).plus(new Decimal(row.idBytes).times(18)).plus(new Decimal(row.labelBytes).times(6)).times(row.parts).times(Decimal.max(1, row.count));
  if (cost.gt(budget) !== row.fallback) throw new Error(JSON.stringify(row));
}
console.log('decimal.js agrees with grid expansion fixture');
