/** 🧪️ Uses an independent SQLite constraint and edit to check the shared text-frame fixtures. */
import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const command = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖼️add-frame";
const fixture = JSON.parse(readFileSync(join(command, "🧪️tests/🔬️unit/text-story.json"), "utf8"));
const owner = readFileSync(join(command, "🦀️.rs"), "utf8");
const existing = 'document.stories.first().map_or_else(|| "story-1".into(), |story| story.id.clone())';
const createsStory = owner.includes("LayoutMutation::CreateStory") && owner.includes('operation.entity_id("story", "add-frame")');
assert.notEqual(owner.includes(existing), createsStory, "Detect exactly one planner policy");
const db = new Database(":memory:");
db.exec("PRAGMA foreign_keys=ON; CREATE TABLE story (id TEXT PRIMARY KEY, content TEXT NOT NULL, runs INTEGER); CREATE TABLE frame (id INTEGER PRIMARY KEY, story TEXT NOT NULL REFERENCES story(id), x REAL, y REAL)");
const story = db.query("SELECT content, runs FROM story WHERE id = ?");
const create = db.query("INSERT INTO story VALUES (?, ?, ?)");
const place = db.query("INSERT INTO frame VALUES (?, ?, ?, ?)");
const addText = (index, position) => db.transaction(() => {
  const handle = createsStory ? `fresh-${index}` : "story-1";
  if (createsStory) create.run(handle, "", 0);
  place.run(index, handle, ...position);
  return handle;
})();
const model = () => db.query("SELECT * FROM story ORDER BY rowid").all();
try {
  if (process.argv.includes("--prove-existing-defect")) {
    assert.equal(createsStory, false);
    assert.throws(() => addText(1, fixture.cases[0].position), /FOREIGN KEY/);
    create.run("story-1", "Existing", 0);
    const first = addText(1, fixture.independence.positions[0]);
    const second = addText(2, fixture.independence.positions[1]);
    assert.equal(first, second);
    db.query("UPDATE story SET content = ? WHERE id = ?").run(fixture.independence.content, first);
    assert.equal(story.get(second).content, fixture.independence.content);
    console.log("Reproduced missing story on Blank and shared edits on an existing page");
  } else {
    assert.equal(createsStory, true);
    for (const row of fixture.cases) {
      if (row.existing) create.run("story-1", "Existing", 0);
      const before = model();
      db.exec("SAVEPOINT scenario");
      const id = addText(1, row.position);
      assert.deepEqual(story.get(id), { content: row.storyContent, runs: row.styleRuns });
      assert.deepEqual(db.query("SELECT x, y FROM frame WHERE story = ?").get(id), { x: row.position[0], y: row.position[1] });
      db.exec("ROLLBACK TO scenario");
      assert.deepEqual(model(), before);
      assert.equal(db.query("SELECT COUNT(*) AS count FROM frame").get().count, 0);
      db.exec("RELEASE scenario; DELETE FROM story");
    }
    create.run("story-1", "Existing", 0);
    const first = addText(1, fixture.independence.positions[0]);
    const second = addText(2, fixture.independence.positions[1]);
    db.query("UPDATE story SET content = ? WHERE id = ?").run(fixture.independence.content, first);
    assert.equal(story.get(first).content, fixture.independence.content);
    assert.equal(story.get(second).content, fixture.independence.secondContent);
    assert.equal(story.get("story-1").content, "Existing");
    console.log("Blank, existing document, distinct edits and transaction rollback passed");
  }
} finally {
  db.close();
}
