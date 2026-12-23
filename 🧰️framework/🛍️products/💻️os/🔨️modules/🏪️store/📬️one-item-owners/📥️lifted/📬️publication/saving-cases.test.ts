import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";

test("saving progress cases agree with SQLite integer arithmetic", async () => {
  const rows = await Bun.file(new URL("saving-cases.json", import.meta.url)).json();
  const db = new Database(":memory:");
  const sql = `SELECT MIN(
    ?1 * MIN(?3, ?2) / MAX(?2, 1)
    + CASE ?4 WHEN 'pending' THEN 0 WHEN 'sealed' THEN 2 * ?1 ELSE CASE ?6 WHEN 0 THEN ?1 * ?5 / (?5 + ?1) ELSE ?1 + ?1 * MIN(?6, ?5) / ?5 END END
    + MIN(?7, ?1), 4 * ?1) AS done`;
  try {
    for (const row of rows) {
      const answer = db.query(sql).get(row.payload, row.operations, row.folded, row.seal, row.length ?? 0, row.hashed ?? 0, row.written) as { done: number };
      expect(answer.done).toBe(row.done);
    }
  } finally {
    db.close();
  }
});
