import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import cases from "./🔣️.json" with { type: "json" };
import { sourceCutOptionV1 } from "../🟦️.ts";

test("source cut flags agree with the independent SQLite oracle", () => {
  const database = new Database(":memory:");
  const select = database.query("SELECT coalesce($flag IN ('--source-cut', '--source-cut=gis'), 0) AS accepted");
  try {
    for (const row of cases) {
      const oracle = select.get({ $flag: row.flag }) as { accepted: number };
      expect(Boolean(oracle.accepted)).toBe(row.accepted);
      expect(sourceCutOptionV1(row.flag ?? undefined)).toBe(row.accepted);
    }
  } finally { database.close(); }
});
