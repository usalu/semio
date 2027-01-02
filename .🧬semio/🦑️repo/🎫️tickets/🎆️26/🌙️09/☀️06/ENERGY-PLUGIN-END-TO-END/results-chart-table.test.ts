import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";

test("the Results summary aggregates only covered periods and preserves the weighted values", async () => {
  const fixture = await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/📑️report/🧪️tests/🧫️fixtures/chart-table.json").json();
  const schema = await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/📑️report/🧪️tests/🧫️fixtures/chart-table.schema.json").json();
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  using db = new Database(":memory:");
  const aggregate = db.query(`WITH spans AS (
    SELECT key, value ->> 0 AS first, value ->> 1 AS last FROM json_each(?1)
  ), samples AS (
    SELECT value ->> 0 AS first, MIN(4294967295, (value ->> 0) + (value ->> 1)) AS last,
      value ->> 2 AS measured FROM json_each(?2)
  ), overlaps AS (
    SELECT spans.key, measured, MIN(spans.last, samples.last) - MAX(spans.first, samples.first) AS hours
    FROM spans CROSS JOIN samples
  )
  SELECT sum(measured * hours) * 1.0 / sum(hours) AS mean, min(measured) AS minimum, max(measured) AS maximum
  FROM overlaps WHERE hours > 0 GROUP BY key ORDER BY key`);
  for (const row of fixture.cases) {
    const actual = aggregate.all(JSON.stringify(row.buckets), JSON.stringify(row.samples)) as { mean: number; minimum: number; maximum: number }[];
    const format = (value: number) => row.locale === "de" ? value.toFixed(2).replace(".", ",") : value.toFixed(2);
    expect(actual.map(({mean, minimum, maximum}) => [mean, minimum, maximum].map(format)), row.name)
      .toEqual(row.rows.map((expected: string[]) => expected.slice(1)));
  }
  const owner = await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/📑️report/🦀️.rs").text();
  const summary = owner.slice(owner.indexOf("pub fn series_table"), owner.indexOf("pub fn duration_values"));
  expect(summary.includes("partition_point")).toBe(true);
  expect(summary.includes("Vec<(f64, u32)>")).toBe(false);
});
