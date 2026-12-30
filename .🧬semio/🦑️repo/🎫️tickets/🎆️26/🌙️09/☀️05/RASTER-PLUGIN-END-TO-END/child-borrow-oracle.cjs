const fs = require('node:fs');
const assert = require('node:assert/strict');
const { isNumber, isString } = require('lodash');
const path = '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🪆️child/🧪️tests/🔎️borrow/🔣️.csv';
for (const line of fs.readFileSync(path, 'utf8').trim().split('\n').slice(1)) {
  const [kind, expected, before, after] = line.split(',');
  const owner = 73;
  const source = kind === 'absent' ? undefined : owner;
  const typed = kind === 'wrong_type' ? isString(source) : isNumber(source);
  assert.equal(typed ? 'value' : 'none', expected, line);
  const owners = 1 + Number(source !== undefined);
  assert.equal(owners, Number(before), line);
  assert.equal(owners, Number(after), line);
}
console.log('Child borrow fixture: all independent lodash type cases passed.');
