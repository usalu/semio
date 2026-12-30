const fs = require("node:fs");
const assert = require("node:assert/strict");
const Decimal = require("decimal.js");
const cases = JSON.parse(fs.readFileSync(require("node:path").join(__dirname, "stock-archive-reservation-cases-dec29.json"), "utf8"));
for (const test of cases.cases) {
  let saved = new Decimal(test.saved), pending = new Map(), committed = new Decimal(0);
  const extent = () => [...pending.values()].reduce((sum, n) => sum.plus(n), saved.plus(committed));
  for (const [action, ...args] of test.steps) {
    if (action === "reserve") {
      const [id, bytes, expected, total] = args;
      const ceiling = new Decimal(cases.limit).minus(new Decimal(cases.limit).div(8).div(bytes <= 4096 ? 2 : 1));
      const allowed = !pending.has(id) && extent().plus(bytes).lte(ceiling);
      assert.equal(allowed, expected, test.name);
      if (allowed) pending.set(id, new Decimal(bytes));
      assert.equal(extent().toNumber(), total, test.name);
    } else if (action === "reset") {
      saved = new Decimal(args[0]); committed = new Decimal(0); pending.clear();
      assert.equal(extent().toNumber(), args[1], test.name);
    } else {
      const [id, expected, total] = args, value = pending.get(id);
      assert.equal(value !== undefined, expected, test.name);
      if (value !== undefined) { if (action === "commit") committed = committed.plus(value); pending.delete(id); }
      assert.equal(extent().toNumber(), total, test.name);
    }
  }
}
console.log(`validated ${cases.cases.length} reservation scenarios with decimal.js`);
