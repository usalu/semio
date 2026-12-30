const fs = require('fs');
const Decimal = require('decimal.js');
const rows = fs.readFileSync(process.argv[2], 'utf8').trim().split('\n').slice(1);
for (const row of rows) {
  const [raw, expected] = row.split(',');
  const value = Number(raw);
  const actual = Number.isFinite(value) && Number.isInteger(value) && new Decimal(value).gte(0) && new Decimal(BigInt(value).toString()).lt(new Decimal(2).pow(64)) ? BigInt(value).toString() : 'invalid';
  if (actual !== expected) throw Error(raw + ': expected ' + expected + ', got ' + actual);
  console.log(raw + ',' + actual);
}
