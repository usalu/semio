import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import rows from "./shell-utility-chord.cases.json";
import { resolveUtilityChordV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⌨️window-scope/🟦️.ts";

test("a utility shortcut changes only its mounted, declaring window", () => {
  using db = new Database(":memory:");
  const oracle = db.query<{ id: string; state: "keep" | "arm" }, [string, string, string, string | null, string]>(`
    SELECT json_extract(w.value, '$.id') AS id,
      CASE WHEN EXISTS (SELECT 1 FROM json_each(?3) WHERE value = ?4) THEN 'keep' ELSE 'arm' END AS state
    FROM json_each(?1) w JOIN json_each(?2) k
      ON json_extract(w.value, '$.windowKindId') = json_extract(k.value, '$.id')
    JOIN json_each(k.value, '$.utilities') u ON u.value = ?5
    WHERE json_extract(w.value, '$.id') = ?4
  `);
  for (const row of rows) {
    const actual = resolveUtilityChordV1(row.kinds, row.mounted, row.windowId, row.utilityId, id => row.armed.includes(id));
    const checked = oracle.get(JSON.stringify(row.mounted), JSON.stringify(row.kinds), JSON.stringify(row.armed), row.windowId, row.utilityId);
    expect([row.id, actual]).toEqual([row.id, row.expected]);
    expect(checked ? { kind: checked.state, windowId: checked.id } : { kind: "unowned" }).toEqual(row.expected);
  }
});
