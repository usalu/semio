import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {resolve} from "node:path";

const path = resolve(import.meta.dirname, "../../../../../../../", `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🖱️world3d-interaction/selection-interruptions.json`);
const fixture = await Bun.file(path).json();

test("the held touch and interrupted edit vectors have distinct terminal actions", () => {
  using db = new Database(":memory:");
  const contact = db.query("SELECT CASE WHEN $elapsed >= $hold THEN 0 ELSE 1 END AS picks");
  const edit = db.query(`
    SELECT CASE WHEN EXISTS(SELECT 1 FROM json_each($events) WHERE value = 'up')
      AND NOT EXISTS(SELECT 1 FROM json_each($events) WHERE value IN ('pinch', 'cancel', 'lost capture'))
      THEN 1 ELSE 0 END AS faceEdits
  `);
  for (const row of fixture.touch) expect(contact.get({$elapsed: row.elapsedMs, $hold: fixture.holdMs})).toEqual({picks: row.picks});
  for (const row of fixture.finishes) expect(edit.get({$events: JSON.stringify(row.events)})).toEqual({faceEdits: row.faceEdits});
  const capture = db.query("SELECT CASE WHEN $pointer = $lost AND NOT $handoff THEN 0 ELSE 1 END AS picks");
  for (const row of fixture.capture) expect(capture.get({$pointer: row.pointerId, $lost: row.lostId, $handoff: Number(row.handoff)})).toEqual({picks: row.picks});
});
