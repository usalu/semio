import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Database } from "bun:sqlite";

const path = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🕹️interaction/🧪️tests/🧫️fixtures/first-drag-invalidation.json";
const fixture = JSON.parse(await readFile(path, "utf8"));
const db = new Database(":memory:");
db.run("CREATE TABLE endpoints (scene INTEGER, x REAL, y REAL)");
const insert = db.query("INSERT INTO endpoints VALUES (?, ?, ?)");
fixture.scenes.forEach((line, scene) => line.forEach(([x, y]) => insert.run(scene, x, y)));
const nearest = db.query("SELECT x,y FROM endpoints WHERE scene=?1 AND (x-?2)*(x-?2)+(y-?3)*(y-?3)<=?4*?4 ORDER BY (x-?2)*(x-?2)+(y-?3)*(y-?3) LIMIT 1");
let changes = 0, prior = "";
for (let i = 0; i < fixture.moveCount; i++) {
  const segment = fixture.segments.findLast(row => row.first <= i);
  const key = `${segment.scene}/${segment.osnap}`;
  if (key !== prior) changes++;
  prior = key;
  const row = segment.osnap ? nearest.get(segment.scene, ...fixture.press, fixture.tolerance) : null;
  assert.deepEqual(row ? [row.x, row.y] : fixture.press, segment.anchor);
  const cursor = fixture.moveFirst.map((value, axis) => value + i * fixture.moveStep[axis]);
  assert.equal(nearest.get(segment.scene, ...cursor, fixture.tolerance), null);
  if (i === fixture.moveCount - 1) cursor.forEach((value, axis) => assert.ok(Math.abs(value - fixture.expectedEnd[axis]) < 1e-8));
}
assert.equal(changes, fixture.cachedAnchorResolutions);
assert.equal(fixture.moveCount, fixture.uncachedMoveAnchorResolutions);
console.log(`SQLite endpoint oracle: ${fixture.moveCount} moves, ${changes} scene/settings intervals`);
