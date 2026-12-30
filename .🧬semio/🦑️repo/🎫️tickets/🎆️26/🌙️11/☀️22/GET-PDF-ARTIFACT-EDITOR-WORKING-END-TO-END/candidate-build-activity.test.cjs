const test = require("node:test");
const assert = require("node:assert/strict");
const { DatabaseSync } = require("node:sqlite");
const { candidateBuildInactive, candidateBuildId } = require("./candidate-build-run.cjs");
const cases = require("./candidate-build-activity-cases.json");
const db = new DatabaseSync(":memory:");
db.exec("CREATE TABLE sample (position INTEGER PRIMARY KEY, elapsed INTEGER, bytes INTEGER, exact INTEGER)");
const insert = db.prepare("INSERT INTO sample VALUES (?, ?, ?, ?)");
const oracle = db.prepare("WITH previous AS (SELECT *, max(CASE WHEN exact THEN bytes END) OVER (ORDER BY position ROWS BETWEEN UNBOUNDED PRECEDING AND 1 PRECEDING) AS high FROM sample), activity AS (SELECT elapsed, max(CASE WHEN exact AND bytes > coalesce(high, 0) THEN elapsed END) OVER (ORDER BY position) AS latest FROM previous) SELECT elapsed - coalesce(latest, 0) >= 100 AS expired FROM activity");
for (const row of cases) test(row.name, () => {
  const inactivity = candidateBuildInactive(0, 100);
  db.exec("DELETE FROM sample");
  for (const [i, step] of row.steps.entries()) insert.run(i, step[0], step[1], Number(step[2]));
  const expected = oracle.all().map(sample => Boolean(sample.expired));
  assert.deepEqual(expected, row.steps.map(step => step[3]));
  assert.deepEqual(row.steps.map(([now, bytes, exact]) => inactivity(now, bytes, exact)), expected);
});
test("only the exact repository run header supplies a candidate identity", () => {
  const id = "20261228T070426701Z-43961-395cub";
  assert.equal(candidateBuildId("Run " + id + ": output and log\n"), id);
  assert.equal(candidateBuildId("later evidence\nRun " + id + ": output and log\n"), undefined);
  assert.equal(candidateBuildId("Run ../foreign: output\n"), undefined);
});
