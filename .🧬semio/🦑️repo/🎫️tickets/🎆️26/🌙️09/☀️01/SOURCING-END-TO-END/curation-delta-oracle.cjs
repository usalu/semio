const { readFileSync } = require('node:fs');
const { createRequire } = require('node:module');
const root = process.cwd();
const Decimal = createRequire(root + '/package.json')('decimal.js');
const path = root + '/✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/curation-delta.json';
for (const row of JSON.parse(readFileSync(path, 'utf8'))) {
  const actual = Decimal.min(8, Decimal.max(0, new Decimal(row.initial).plus(row.delta))).toNumber();
  if (actual !== row.expected) throw new Error(JSON.stringify({ row, actual }));
}
console.log('decimal.js agrees with all curation delta cases');
