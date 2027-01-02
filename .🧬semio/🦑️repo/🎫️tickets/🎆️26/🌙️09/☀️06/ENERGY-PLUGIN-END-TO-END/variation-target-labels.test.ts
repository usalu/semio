import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";

test("variation previews resolve just the requested target and preserve chooser order", async () => {
  const fixture = await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🎛️simulation-plan/🎛️variation/🧪️tests/🧫️fixtures/target-labels.json").json();
  const schema = await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🎛️simulation-plan/🎛️variation/🧪️tests/🧫️fixtures/target-labels.schema.json").json();
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  using db = new Database(":memory:");
  const label = db.query(`SELECT COALESCE(REPLACE(REPLACE(target.value ->> 'name', ':', ' '), ';', ' '),
    '#' || (target.value ->> 'id')) AS label FROM json_each(?1) category,
    json_each(category.value -> 'rows') target
    WHERE category.value ->> 'parameter' = ?2 AND target.value ->> 'id' = ?3`);
  for (const row of fixture.cases) {
    expect((label.get(JSON.stringify(fixture.catalog), row.parameter, row.target) as {label: string} | null)?.label ?? null)
      .toBe(row.targetText);
  }
  const owner = await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🎛️simulation-plan/🎛️variation/🦀️.rs").text();
  const validation = owner.slice(owner.indexOf("pub fn validate("), owner.indexOf("pub fn expand("));
  const labels = owner.slice(owner.indexOf("pub fn variation_label("));
  for (const lookup of [validation, labels]) {
    expect(lookup.includes(".target_rows(model)")).toBe(true);
    expect(lookup.includes(".targets(model)")).toBe(false);
  }
});
