import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";
import law from "./history-sink.json" with { type: "json" };
import schema from "./history-sink.schema.json" with { type: "json" };
test("ordered sink pages retain exact bytes", () => {
  expect(semioSchemaAjvV1({ strict: true }).validate(schema, law)).toBe(true);
  const db = new Database(":memory:");
  try {
    for (const size of law.pageSizes) {
      const row = db.query(`WITH RECURSIVE pages(pos, part) AS (SELECT 1, substr(?1, 1, ?2) UNION ALL SELECT pos + ?2, substr(?1, pos + ?2, ?2) FROM pages WHERE pos + ?2 <= length(?1)) SELECT lower(hex(group_concat(part, ''))) AS bytes FROM pages`).get(law.payload, size);
      expect(row).toEqual({ bytes: law.payloadHex });
    }
  } finally { db.close(); }
});
