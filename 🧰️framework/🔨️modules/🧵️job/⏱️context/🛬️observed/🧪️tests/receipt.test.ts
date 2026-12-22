import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020";
import schema from "./receipt.schema.json";
import cases from "./receipt.json";

test("a Source receipt requires confirmation and both observed values", () => {
  expect(new Ajv2020({strict:true}).validate(schema, cases)).toBe(true);
  const db = new Database(":memory:");
  try {
    for (const row of cases) {
      const result = db.query("SELECT ? AND ? AND ? AS available").get(Number(row.confirmed), Number(row.progress), Number(row.work)) as {available:number};
      expect(Boolean(result.available)).toBe(row.available);
    }
  } finally { db.close(); }
});
