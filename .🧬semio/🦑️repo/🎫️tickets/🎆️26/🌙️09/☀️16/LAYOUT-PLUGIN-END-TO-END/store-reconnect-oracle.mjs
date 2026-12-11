/** 🧮 Replays the Store reconnect fixture independently in SQLite. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";

const fixture = new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🔬️unit/🎭️native-actor-tests-module/🔁️two-host-convergence-reconnect-and-fixture-replay-laws/reconnect.json", import.meta.url);
const { values, expected } = JSON.parse(readFileSync(fixture, "utf8"));
const db = new DatabaseSync(":memory:");
try {
  db.exec("CREATE TABLE events (ordinal INTEGER PRIMARY KEY, peer TEXT NOT NULL, value INTEGER NOT NULL) STRICT");
  const append = db.prepare("INSERT INTO events VALUES (?, ?, ?)");
  const stateAt = db.prepare("SELECT value FROM events WHERE ordinal <= ? ORDER BY ordinal DESC LIMIT 1");
  const catchUp = db.prepare("SELECT ordinal, value FROM events WHERE ordinal > ? ORDER BY ordinal");

  append.run(1, "A", values[0]);
  const prior = stateAt.get(1).value;
  append.run(2, "A", values[1]);
  assert.equal(stateAt.get(1).value, prior);
  const backlog = catchUp.all(1).map(({ ordinal, value }) => ({ ordinal, value }));
  assert.deepEqual(backlog, [{ ordinal: 2, value: expected[1] }]);
  append.run(3, "B", values[2]);

  const observed = [prior, backlog[0].value, stateAt.get(3).value];
  assert.deepEqual(observed, expected);
  assert.deepEqual(catchUp.all(2).map(row => row.value), [expected[2]]);
  console.log(JSON.stringify({ replay: observed, backlog }));
} finally {
  db.close();
}
