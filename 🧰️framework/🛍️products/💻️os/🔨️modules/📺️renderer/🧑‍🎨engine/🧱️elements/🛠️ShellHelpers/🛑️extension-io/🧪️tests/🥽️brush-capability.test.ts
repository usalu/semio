import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { puzzle3dAnnounceableBrushMeshUrls } from "../🟦️.ts";
import cases from "./🥽️brush-capability.json";

test("only surfaces declaring a numeric mesh residency announce brush meshes", () => {
  using sqlite = new Database(":memory:");
  const canAnnounce = sqlite.query<{ enabled: number }, [string | null]>(`
    SELECT CASE WHEN json_type(?1, '$.meshResidency') = 'integer'
      AND json_extract(?1, '$.meshResidency') >= 0 THEN 1 ELSE 0 END AS enabled
  `);
  for (const row of cases) {
    const value = row.interaction === null ? undefined : JSON.parse(row.interaction).meshResidency;
    const residency = typeof value === "number" && Number.isSafeInteger(value) && value >= 0 ? value : undefined;
    const expected = Number(row.enabled);
    expect(canAnnounce.get(row.interaction)?.enabled, row.id).toBe(expected);
    expect(puzzle3dAnnounceableBrushMeshUrls(residency, [{ url: "/mesh/base.glb" }]).length, row.id).toBe(expected);
  }
});
