import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";

const workspace = new URL("../../../../../../../", import.meta.url);
const fixture = new URL("🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/🧪️tests/🎟️draw-measurement/cases.json", workspace);

test("the draw census preserves the source fuel and the following phase", async () => {
  const rows = await Bun.file(fixture).json();
  using sqlite = new Database(":memory:");
  const measure = sqlite.query(`
    SELECT min($instances + 1, 32, $fuel - 1) AS measuredItems,
      CASE WHEN $instances + 3 <= min(32, $fuel - 1) THEN 'Overlay' ELSE 'Draw' END AS section
  `);
  for (const row of rows) {
    expect(measure.get({ $instances: row.instances, $fuel: row.fuel })).toEqual({
      measuredItems: row.measuredItems, section: row.section,
    });
  }
});
