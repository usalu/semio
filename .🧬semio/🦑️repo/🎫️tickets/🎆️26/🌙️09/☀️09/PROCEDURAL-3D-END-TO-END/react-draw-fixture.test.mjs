import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import cases from "./react-draw-fixture.json" with { type: "json" };
import { reactFixtureDrawnV1 } from "./🔍️watch-evidence.mjs";

test("React fixture draw follows the active revision", () => {
  const sqlite = new Database(":memory:");
  const oracle = sqlite.query("select ?1 is not null and length(?1) > 0 and ?1 = ?2 and ?3 > 0 as ok");
  for (const row of cases) {
    const independent = Boolean(oracle.get(row.surfaceRevision, row.drawRevision, row.vertices).ok);
    expect(independent).toBe(row.expected);
    expect(reactFixtureDrawnV1(row)).toBe(independent);
  }
  sqlite.close();
});
