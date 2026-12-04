import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readRustPolicyV1, validateRustDocumentV1 } from "../../🟦️.ts";
import { rustHeldLinesV1, type RustHeldV1 } from "../../🛡️guard/🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

test("the held board retention and diagnostic order match SQLite", () => {
  const period = readRustPolicyV1().held.timeToLiveMinutes * 60_000;
  const valid = fixture.records.filter(record => !validateRustDocumentV1("Held", record).length);
  using database = new Database(":memory:");
  const ids = database.query("SELECT json_extract(value,'$.id') id FROM json_each(?1) WHERE ?2 - json_extract(value,'$.atMs') <= ?3");
  const kept = ids.all(JSON.stringify(valid.flatMap(record => record.rows)), fixture.now, period) as { id: string }[];
  expect(kept.map(row => row.id)).toEqual(fixture.expected.kept);
  const selected = valid.map(record => ({ ...record, rows: record.rows.filter(row => kept.some(item => item.id === row.id)) })) as RustHeldV1[];
  const output = rustHeldLinesV1(selected, fixture.now, "en");
  expect(output[1]).toContain(fixture.expected.latest);
  expect(output[1]).toContain(fixture.expected.firstError);
});
