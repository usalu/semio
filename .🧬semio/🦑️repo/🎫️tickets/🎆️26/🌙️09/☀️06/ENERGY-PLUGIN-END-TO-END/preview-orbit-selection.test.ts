import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {resolve} from "node:path";

const path = resolve(import.meta.dirname, "../../../../../../../", `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🖱️world3d-interaction/orbit-selection.json`);
const fixture = await Bun.file(path).json();

test("the entire contact path determines whether release can select", () => {
  using db = new Database(":memory:");
  const count = db.query(`
    SELECT CASE WHEN MAX(pow(json_extract(value, '$[0]'), 2) + pow(json_extract(value, '$[1]'), 2)) > 16
      THEN 0 ELSE 1 END AS selects FROM json_each($moves)
  `);
  for (const row of fixture) {
    expect(count.get({$moves: JSON.stringify(row.moves)})).toEqual({selects: row.selects});
  }
});
