import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { durableReplayV1 } from "../🟦️.ts";
import cases from "./cases.json" with { type: "json" };

test.each(cases)("$id", ({ rows, singles, held, groups, refused }) => {
  const records = rows.map((row) => {
    const group = "group" in row ? { id: row.group, size: row.size, ...("parts" in row ? { parts: row.parts!.map((part) => Uint8Array.from(part)) } : {}) } : undefined;
    const exact = { mutation_id: row.kind === "wrong" ? "other" : row.id };
    const payload = row.kind === "empty" ? null : row.kind === "domain" ? { domain: { id: row.id } } : { exact, ...(group ? { group } : {}), ...(row.kind === "held" ? { localOnly: true } : {}) };
    return { id: row.id, payload };
  });
  const result = durableReplayV1(records);
  expect(result.singles.map((row) => row.id)).toEqual(singles);
  expect(result.held.map((row) => row.id)).toEqual(held);
  expect(result.groups.map((group) => group.members.map((row) => row.id))).toEqual(groups);
  expect(result.refused).toBe(refused);

  const database = new Database(":memory:");
  try {
    const valid = database.query(`select json_group_array(ids) as groups from (
      select json_group_array(json_extract(value, '$.id')) as ids
      from json_each(?1) where json_type(value, '$.group') = 'text'
      group by json_extract(value, '$.group')
      having min(json_extract(value, '$.size')) = count(*) and max(json_extract(value, '$.size')) = count(*)
        and sum(json_type(value, '$.parts') is 'array') = 1
      order by min(key)
    )`).get(JSON.stringify(rows)) as { groups: string };
    expect(JSON.parse(valid.groups).map((value: string) => JSON.parse(value))).toEqual(groups);
  } finally { database.close(); }
});
