const fs = require('node:fs');
const { createRequire } = require('node:module');
const _ = createRequire(process.cwd() + '/package.json')('lodash');
const cases = JSON.parse(fs.readFileSync(__dirname + '/native-packet-array-laws.json', 'utf8'));
function oracle({ rows, arrays }) {
  const count = _.sum(rows);
  if (count < 1 || count > 16384) return 'capacity';
  let covered = [];
  for (const [top, left, bottom, right] of arrays) {
    if (top > bottom || left > right) return 'bounds';
    if (bottom >= rows.length) return 'outside';
    for (let y = top; y <= bottom; y++) {
      if (right >= rows[y]) return 'outside';
      const cells = _.range(left, right + 1).map(x => [y, x]);
      if (_.intersectionWith(covered, cells, _.isEqual).length) return 'overlap';
      covered = covered.concat(cells);
    }
  }
  return 'complete';
}
for (const test of cases) {
  const result = oracle(test);
  if (result !== test.result) throw new Error(JSON.stringify({ test, result }));
}
console.log('lodash oracle: ' + cases.length + ' cases passed');
