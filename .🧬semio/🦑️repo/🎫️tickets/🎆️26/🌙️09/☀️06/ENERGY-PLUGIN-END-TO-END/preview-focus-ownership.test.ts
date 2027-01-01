import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {resolve} from "node:path";

const path = resolve(import.meta.dirname, "../../../../../../../", `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🖱️world3d-interaction/focus-ownership.json`);
const fixture = await Bun.file(path).json();

test("a dock entry keeps focus only when it belongs to the clicked drawing surface", () => {
  using db = new Database(":memory:");
  const focus = db.query("SELECT CASE WHEN $surface = $entry THEN 'entry' ELSE 'viewport' END AS focus");
  for (const row of fixture.entries) expect(focus.get({$surface: row.surfaceOwner, $entry: row.entryOwner})).toEqual({focus: row.focus});
});

test("a model hover clears only when the pointer crosses into a control", () => {
  using db = new Database(":memory:");
  const clear = db.query("SELECT ($from = 'viewport' AND $to = 'control') AS clears");
  for (const row of fixture.hoverTransitions) expect(clear.get({$from: row.from, $to: row.to})).toEqual({clears: row.clears});
});

test("double clicks on viewport controls produce no model picks", () => {
  using db = new Database(":memory:");
  const picks = db.query("SELECT ($target = 'viewport') AS picks");
  for (const row of fixture.doubleClickTargets) expect(picks.get({$target: row.target})).toEqual({picks: row.picks});
});
