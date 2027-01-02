import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./name-parts-cases.json" with { type: "json" };
import schema from "./name-parts.schema.json" with { type: "json" };

test("Name part vectors agree with SQLite and the authored IfcLabel width", async () => {
  expect(new Ajv().compile(schema)(fixture)).toBe(true);
  const catalog = await Bun.file(new URL("../🧬️schema/📚️catalog/🔣️.json", import.meta.url)).json();
  const maxScalars: number = catalog.types.IFCLABEL.typeExpr.width;
  expect(maxScalars).toBe(255);
  const db = new Database(":memory:");
  try {
    const bytes = db.query<{ bytes: number; scalars: number }, [string]>("SELECT length(CAST(?1 AS BLOB)) AS bytes, length(?1) AS scalars");
    for (const row of fixture.cases) {
      const value = row.prefix + row.unit.repeat(row.repeat);
      expect(bytes.get(value)?.bytes, row.id).toBe(row.bytes);
      expect(row.partBytes.reduce((a, b) => a + b, 0), row.id).toBe(row.bytes);
      expect(row.partBytes.every((n) => n <= 512) && row.bytes <= 1020 && (bytes.get(value)?.scalars ?? maxScalars + 1) <= maxScalars, row.id).toBe(row.accepted);
    }
  } finally { db.close(); }
});
