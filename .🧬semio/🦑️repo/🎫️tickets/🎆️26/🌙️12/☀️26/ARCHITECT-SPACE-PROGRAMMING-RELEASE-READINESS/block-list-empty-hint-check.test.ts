import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { blockListShowsEmptyHintV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧩️BlockListHost/🧭️model/🟦️.ts";

const cases = JSON.parse(readFileSync(new URL("./block-list-empty-hint-cases.json", import.meta.url), "utf8"));
test("empty block hints require an available palette", () => {
  const db = new Database(":memory:");
  try {
    const oracle = db.query("SELECT ? = 0 AND ? > 0 AS visible");
    for (const row of cases) {
      expect(blockListShowsEmptyHintV1(row.blocks, row.palette)).toBe(row.show);
      expect(Boolean((oracle.get(row.blocks, row.palette) as { visible: number }).visible)).toBe(row.show);
    }
  } finally { db.close(); }
});
