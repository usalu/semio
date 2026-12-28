import { createRequire } from 'node:module';
import { readFileSync } from 'node:fs';
const require = createRequire(process.cwd() + '/package.json');
const Decimal = require('decimal.js');
const Ajv = require('ajv/dist/2020');
const root = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🛠️gestures/🔣️locale";
const rows = JSON.parse(readFileSync(root + '.json', 'utf8'));
const validate = new Ajv().compile(JSON.parse(readFileSync(root + '.schema.json', 'utf8')));
if (!validate(rows)) throw Error(JSON.stringify(validate.errors));
for (const row of rows) {
  if (row.entry === 'invalid') continue;
  let body = row.text.replace(/^@/, '').replace(/[°m]/g, '');
  const parts = body.split(row.entry === 'polar' ? '<' : row.entry === 'length' ? /$^/ : row.locale === 'de' ? ';' : /[,;]/);
  const actual = parts.map(value => new Decimal(row.locale === 'de' ? value.trim().replace(',', '.') : value.trim()).toNumber());
  if (JSON.stringify(actual) !== JSON.stringify(row.values)) throw Error(JSON.stringify({row, actual}));
}
console.log('Schema and independent decimal oracle passed ' + rows.length + ' vectors');
