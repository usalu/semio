import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020";
import fixture from "./atomic-group-search.json";
import schema from "./atomic-group-search.schema.json";
import { GroupSearch } from "./atomic-group-search.ts";

function freeze<T>(value: T): T {
  if (value && typeof value === "object" && !Object.isFrozen(value)) {
    for (const child of Object.values(value)) freeze(child);
    Object.freeze(value);
  }
  return value;
}

test("bounded complete-group search agrees with independent SQLite vectors", () => {
  expect(new Ajv2020().compile(schema)(fixture)).toBe(true);
  using db = new Database(":memory:");
  const oracle = db.query(`SELECT CASE WHEN json(?1 -> '$.scope') != json(?1 -> '$.current') OR json_type(?1,'$.cancelAfter') != 'null' OR (SELECT count(*) FROM json_each(?1,'$.candidates') WHERE json_extract(value,'$.authoredId')=json_extract(?1,'$.authoredId')) != 1 OR EXISTS(SELECT 1 FROM json_each(?1,'$.candidates') c WHERE json_extract(c.value,'$.authoredId')=json_extract(?1,'$.authoredId') AND (json_array_length(c.value,'$.rows') != json_array_length(?1,'$.original') OR EXISTS(SELECT 1 FROM json_each(?1,'$.original') o WHERE o.value IS NOT json_extract(c.value, '$.rows[' || o.key || ']')))) THEN 'unavailable' ELSE 'provisional' END AS result`);
  for (const row of fixture.cases) {
    const frozen = freeze(structuredClone(row));
    const search = new GroupSearch(frozen.scope, frozen.authoredId, frozen.original, frozen.candidates);
    let result: string = "pending", turns = 0;
    while (result === "pending" && turns < 100) {
      result = search.step(frozen.current, frozen.original, frozen.candidates, frozen.cancelAfter !== null && turns >= frozen.cancelAfter);
      turns++;
    }
    expect(result, row.id).toBe(row.expected);
    expect((oracle.get(JSON.stringify(row)) as {result: string}).result, row.id).toBe(row.expected);
  }
});

test("reborrow and retirement reject stale owner and late cancellation", () => {
  const row = freeze(structuredClone(fixture.cases[0]!));
  const changed = { ...row.scope, revision: "different" };
  const stale = new GroupSearch(row.scope, row.authoredId, row.original, row.candidates);
  expect(stale.step(row.scope, row.original, row.candidates, false)).toBe("pending");
  expect(stale.step(changed, row.original, row.candidates, false)).toBe("unavailable");
  const wrong = new GroupSearch(row.scope, row.authoredId, row.original, row.candidates);
  expect(wrong.step(row.scope, freeze([...row.original]), row.candidates, false)).toBe("unavailable");
  const ended = new GroupSearch(row.scope, row.authoredId, row.original, row.candidates);
  while (ended.phase !== "retire") expect(ended.step(row.scope, row.original, row.candidates, false)).toBe("pending");
  expect(ended.step(row.scope, row.original, row.candidates, false)).toBe("provisional");
  expect(ended.step(changed, row.original, row.candidates, false)).toBe("unavailable");
  const late = new GroupSearch(row.scope, row.authoredId, row.original, row.candidates);
  while (late.phase !== "retire") expect(late.step(row.scope, row.original, row.candidates, false)).toBe("pending");
  expect(late.step(row.scope, row.original, row.candidates, true)).toBe("unavailable");
  expect(late.step(row.scope, row.original, row.candidates, false)).toBe("unavailable");
});
