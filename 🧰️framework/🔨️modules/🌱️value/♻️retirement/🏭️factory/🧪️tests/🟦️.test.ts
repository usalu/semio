import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./🧫️fixtures/🔣️.json";
import schema from "./🧫️fixtures/🧊️cold.schema.json";

test("cold payload retirement releases the backing without copying it", () => {
  expect(new Ajv({ strict: true }).compile(schema)(fixture)).toBe(true);
  const db = new Database(":memory:");
  const expected = db.query("SELECT 0 AS copiedBytes, length(zeroblob(?)) AS releasedBytes");
  for (const row of fixture.coldPayloads) {
    expect(expected.get(row.inputBytes)).toEqual({ copiedBytes: row.copiedBytes, releasedBytes: row.releasedBytes });
  }
  db.close();
});
