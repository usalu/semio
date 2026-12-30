/** 🧪️ Independent protobuf framing and SQLite decision for the archive-budget fixture. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { Writer } from "protobufjs/minimal";

const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🧪️tests/🔬️unit";
const fixture = JSON.parse(readFileSync(`${root}/archive-budget.json`, "utf8"));
const schema = JSON.parse(readFileSync(`${root}/archive-budget.schema.json`, "utf8"));

test("protobuf framing and SQLite agree with the neutral optional-head cases", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const db = new Database(":memory:");
  for (const row of fixture.cases) {
    const size = (spr: number) => Writer.create().uint32(1).bytes(new Uint8Array(row.pack)).bytes(new Uint8Array(spr)).uint32(0).finish().length;
    const headed = size(row.headed), headless = size(row.headless);
    const result = db.query("select case when ?1<=?3 then 'headed' when ?2<=?3 then 'headless' else 'refused' end as selection").get(headed, headless, fixture.maximum) as { selection: string };
    expect([row.name, result.selection]).toEqual([row.name, row.selection]);
  }
  db.close();
});
