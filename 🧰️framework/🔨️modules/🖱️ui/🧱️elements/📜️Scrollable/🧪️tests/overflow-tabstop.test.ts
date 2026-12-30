import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import cases from "./overflow-cases.json" with { type: "json" };

test("overflow fixture matches the SQL axis oracle", () => {
  const db = new Database(":memory:");
  try {
    const query = db.query("select ((?1 != 'horizontal' and ?2 > ?3) or (?1 != 'vertical' and ?4 > ?5)) overflow");
    for (const row of cases) {
      const result = query.get(row.axis, row.scrollHeight, row.height, row.scrollWidth, row.width) as { overflow: number };
      expect(Boolean(result.overflow)).toBe(row.expected);
    }
  } finally { db.close(); }
});
