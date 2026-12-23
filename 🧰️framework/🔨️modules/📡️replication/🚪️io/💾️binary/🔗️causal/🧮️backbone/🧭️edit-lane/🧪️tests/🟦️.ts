/** 🧪️ The shared lane fixture; `bun:sqlite` recomputes the part counts. */
import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";

import { editLane } from "../🟦️.ts";
import rows from "./🔣️.json" with { type: "json" };

test("an edit above the batch limit leaves as one atomic group", () => {
  const db = new Database(":memory:");
  try {
    for (const row of rows) {
      const lane = editLane(row.bytes);
      expect(lane.lane).toBe(row.lane as never);
      if (lane.lane !== "atomic") continue;
      expect(lane.parts).toBe(row.parts);
      expect((db.query("select (? + 65535) / 65536 as parts").get(row.bytes) as { parts: number }).parts).toBe(row.parts);
    }
  } finally {
    db.close();
  }
});
