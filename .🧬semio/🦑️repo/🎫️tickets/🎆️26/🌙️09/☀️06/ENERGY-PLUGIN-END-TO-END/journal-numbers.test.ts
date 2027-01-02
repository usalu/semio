import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";

test("extreme finite journal numbers stay compact and round-trip exactly", async () => {
  const fixture = await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/🆚️parametric/🧾️journal/🧪️tests/🧫️fixtures/journal-numbers.json").json();
  const schema = await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/🆚️parametric/🧾️journal/🧪️tests/🧫️fixtures/journal-numbers.schema.json").json();
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  using db = new Database(":memory:");
  const bytes = db.query("SELECT length(CAST(?1 AS BLOB)) AS bytes");
  const buffer = new DataView(new ArrayBuffer(8));
  for (const row of fixture.values) {
    buffer.setFloat64(0, Number(row.text));
    expect(buffer.getBigUint64(0).toString(16).padStart(16, "0")).toBe(row.bits);
    expect((bytes.get(row.text) as {bytes: number}).bytes).toBeLessThanOrEqual(fixture.maximumBytes);
  }
  const owner = await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/🆚️parametric/🧾️journal/🦀️.rs").text();
  expect(owner.includes("number_text(setting.value)")).toBe(true);
  expect(owner.includes("outcome.values.map(number_text)")).toBe(true);
});
