/** 🧪️ SQLite (third-party) recomputes which pictures a run did not place, as the fixture states them. */
import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import table from "../../🧫️fixtures/🔣️.json";

test("a refusal states one reason and at most two tips, and a limit none", () => {
  for (const row of table.refusals) {
    expect(row.en.length).toBe(row.de.length);
    expect(row.en.length).toBeLessThanOrEqual(3);
    expect(row.en.length === 1).toBe(row.cause === "internal");
    expect(row.en.every((sentence, index) => sentence !== row.de[index])).toBe(true);
  }
});

test("the pictures to take again are the ones without a camera", () => {
  const database = new Database(":memory:");
  const query = database.query("WITH RECURSIVE picture(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM picture WHERE i + 1 < ?1) SELECT i FROM picture WHERE i NOT IN (SELECT value FROM json_each(?2))");
  for (const row of table.cases) {
    if (!("retake" in row)) continue;
    const stream = row.streams[0]!;
    expect(query.all(stream.pictures, JSON.stringify([...stream.placed, ...(("blurred" in stream && stream.blurred) || [])])).map((found) => (found as { i: number }).i)).toEqual((row as { retake: number[] }).retake);
  }
});
