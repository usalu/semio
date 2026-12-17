import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "../../../../🧪️tests/🧫️fixtures/🧬️mutations/🧭️cell-address/duplicate-sheet-name.json";

test("duplicate sheet names identify different selected and first matching parts", () => {
  using db = new Database(":memory:");
  const row = db.query(`SELECT CAST(selected.key AS INTEGER) AS selected, CAST(first.key AS INTEGER) AS first FROM json_each(?1, '$.sheets') AS selected JOIN json_each(?1, '$.sheets') AS first ON json_extract(first.value, '$.name') = json_extract(selected.value, '$.name') WHERE selected.key = ?2 ORDER BY CAST(first.key AS INTEGER) LIMIT 1`).get(JSON.stringify(fixture), fixture.selected) as {selected:number;first:number};
  expect(row.selected).toBe(fixture.selected);
  expect(row.first).toBe(fixture.expectedNameMatch);
  expect(row.first).not.toBe(row.selected);
});
