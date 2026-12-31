import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";

const cases: { name: string; windowId: string | null; windows: { id: string; kind: string }[]; target: string | null }[] = await Bun.file("✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🎮️interaction-behavior/panel-placement-target.json").json();

test("SQLite resolves the exact or sole Workpiece in each placement case", () => {
  using database = new Database(":memory:");
  const pick = database.query<{ target: string | null }, [string, string | null]>(`
    SELECT CASE WHEN count(*) = 1 THEN min(json_extract(item.value, '$.id')) END AS target
    FROM json_each(?1) AS item
    WHERE json_extract(item.value, '$.kind') = 'workpiece'
      AND (?2 IS NULL OR json_extract(item.value, '$.id') = ?2)
  `);
  for (const row of cases) {
    expect(pick.get(JSON.stringify(row.windows), row.windowId)?.target, row.name).toBe(row.target);
  }
});
