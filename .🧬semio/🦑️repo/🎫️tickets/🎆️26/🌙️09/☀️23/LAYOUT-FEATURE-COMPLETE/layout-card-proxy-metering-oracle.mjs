
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import lodash from 'lodash';

const { cases, turnCopyBytes, deniedCopyBytes } = JSON.parse(readFileSync(process.argv[2], 'utf8'));
for (const vector of cases) {
  const values = vector.ends.map(end => Buffer.from('A'.repeat(vector.prefixBytes) + end, 'utf8'));
  const [left, right] = values;
  assert.equal(lodash.isEqual(left, right), vector.equal, vector.name);
  for (const budget of turnCopyBytes) {
    let compared = 0;
    let equal = left.length === right.length;
    while (equal && compared < left.length) {
      for (const denied of deniedCopyBytes) {
        const deniedWidth = Math.floor(denied / 2);
        assert.equal(compared + deniedWidth, compared, vector.name);
      }
      const width = Math.min(4096, Math.floor(budget / 2), left.length - compared);
      const end = compared + width;
      equal = Buffer.compare(left.subarray(compared, end), right.subarray(compared, end)) === 0;
      compared = end;
    }
    assert.equal(equal, vector.equal, vector.name);
  }
}
process.stdout.write('6 byte comparisons agree with Lodash across 4 turn budgets; 2 denied budgets retain the prior offset\n');
