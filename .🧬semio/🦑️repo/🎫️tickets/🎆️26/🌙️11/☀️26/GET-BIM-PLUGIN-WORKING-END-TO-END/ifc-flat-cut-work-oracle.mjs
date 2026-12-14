import assert from 'node:assert/strict';
let cases = 0;
for (let n = 0; n <= 1024; n++) {
  const bound = n === 0 ? 0 : Math.floor(Math.log2(n)) + 1;
  for (let target = 0; target < 2 * n + 1; target++) {
    let lo = 0, hi = n, probes = 0;
    while (lo < hi) {
      const middle = lo + Math.floor((hi - lo) / 2);
      probes++;
      const cmp = 2 * middle - target;
      if (cmp < 0) lo = middle + 1;
      else if (cmp > 0) hi = middle;
      else break;
    }
    assert.ok(probes <= bound);
    cases++;
  }
}
assert.equal(cases, 1050625);
