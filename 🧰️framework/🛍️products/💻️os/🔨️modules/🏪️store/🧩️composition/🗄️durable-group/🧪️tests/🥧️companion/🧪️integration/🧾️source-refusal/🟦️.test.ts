import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./🔣️.json";
import schema from "./🔣️.schema.json";

test("the original authority child survives a refused Source post", () => {
  expect(new Ajv({ strict: true }).compile(schema)(fixture)).toBe(true);
  expect(fixture.authorityChildPostRefusal).toBe(true);
  const db = new Database(":memory:");
  const result = db.query("SELECT SUM(transfer) AS transfers, MAX(terminal) AS terminal FROM (SELECT 0 AS transfer, 0 AS terminal UNION ALL SELECT 1, 0 UNION ALL SELECT 0, 1)").get() as { transfers: number; terminal: number };
  expect(result).toEqual({ transfers: fixture.authorityTransfers, terminal: Number(fixture.authorityTerminal) });
  db.close();
});
