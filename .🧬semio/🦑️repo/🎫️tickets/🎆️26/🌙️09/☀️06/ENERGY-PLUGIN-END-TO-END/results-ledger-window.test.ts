import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import Ajv from "ajv";

test("the selected run reads only cadence samples that overlap the visible hours", () => {
  const cases = JSON.parse(readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/📑️report/🧪️tests/🧫️fixtures/sample-window.json", "utf8"));
  const schema = JSON.parse(readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/📑️report/🧪️tests/🧫️fixtures/sample-window.schema.json", "utf8"));
  expect(new Ajv().validate(schema, cases)).toBe(true);
  const db = new Database(":memory:");
  try {
    const overlaps = db.query(`WITH RECURSIVE span(number, first, last) AS (
      SELECT 0, 0, MIN(?2, CASE ?1 WHEN 'hour' THEN 1 WHEN 'day' THEN 24 WHEN 'month' THEN (unixepoch(date(?5, 'start of month', '+1 month')) - unixepoch(?5)) / 3600 ELSE ?2 END)
      WHERE ?2 > 0
      UNION ALL SELECT number + 1, last,
        MIN(?2, last + CASE ?1 WHEN 'hour' THEN 1 WHEN 'day' THEN 24 WHEN 'month' THEN (unixepoch(date(?5, '+' || last || ' hours', 'start of month', '+1 month')) - unixepoch(date(?5, '+' || last || ' hours'))) / 3600 ELSE ?2 END)
      FROM span WHERE last < ?2
    ) SELECT COALESCE(MIN(number), 0) first, COUNT(*) count
      FROM span WHERE MAX(first, ?3) < MIN(last, ?4)`);
    for (const row of cases) {
      const date = row.start.map((part: number, index: number) => String(part).padStart(index === 0 ? 4 : 2, "0")).join("-");
      expect(overlaps.get(row.period, row.filled, row.window[0], row.window[1], date))
        .toEqual({first: row.first, count: row.count});
    }
  } finally { db.close(); }
});

test("Hourly requests its selected range from the ledger while Duration requests the run", () => {
  const window = readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results/🦀️.rs", "utf8");
  const report = readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/📑️report/🦀️.rs", "utf8");
  const ledger = readFileSync("✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🧾️results/📒️ledger/👁️view/🦀️.rs", "utf8");
  expect(window.includes("let samples = measured_samples(start..end);")).toBe(true);
  expect(window.includes("let samples = measured_samples(0..figures.hours_filled);")).toBe(true);
  expect(report.includes("figures.series_values_in(source, index, range)")).toBe(true);
  expect(ledger.includes("Self::column(source, offset + start * 4, end - start)")).toBe(true);
});
