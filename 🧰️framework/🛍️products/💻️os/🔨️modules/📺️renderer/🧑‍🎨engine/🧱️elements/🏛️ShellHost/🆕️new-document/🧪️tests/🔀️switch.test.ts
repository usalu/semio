import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { newDocumentBySwitchV1 } from "../🟦️.ts";
import fixture from "../🧫️fixtures/switch.json";

test("New uses the empty-example switch only for a library with examples", async () => {
  using db = new Database(":memory:");
  for (const row of fixture.cases) {
    let calls = 0;
    const result = await newDocumentBySwitchV1({ library: row.library, examples: row.examples, switchToEmpty: async () => { calls++; return { kind: row.kind }; } });
    const expected = db.query("select case when ?1=0 or ?2=0 then null when ?3='applied' then 1 else 0 end result").get(Number(row.library), row.examples, row.kind) as { result: number | null };
    expect(result).toBe(expected.result === null ? null : Boolean(expected.result));
    expect(result).toBe(row.expected);
    expect(calls).toBe(row.calls);
  }
  const error = new Error("switch failed");
  await expect(newDocumentBySwitchV1({ library: true, examples: 1, switchToEmpty: async () => { throw error; } })).rejects.toBe(error);
});
