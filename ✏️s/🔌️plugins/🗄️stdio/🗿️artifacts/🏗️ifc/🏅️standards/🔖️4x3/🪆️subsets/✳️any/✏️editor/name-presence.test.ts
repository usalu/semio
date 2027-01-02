import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./name-presence-cases.json" with { type: "json" };
import schema from "./name-presence.schema.json" with { type: "json" };

test("presence intents preserve the selected identity and exact nullable draft", () => {
  expect(new Ajv().compile(schema)(fixture)).toBe(true);
  const db = new Database(":memory:");
  try {
    const apply = db.query<{ result: string }, [string, string | null]>("SELECT json_set(?1, '$.name', ?2) AS result");
    for (const row of fixture.cases) expect(JSON.parse(apply.get(JSON.stringify(row.input), row.value)!.result), row.id).toEqual(row.output);
  } finally { db.close(); }
});
