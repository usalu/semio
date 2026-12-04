import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import cases from "./late-current.json" with { type: "json" };
import { runPlaygroundComponentPassesV1 } from "../🟦️.ts";

test("planned passes recheck current publications without weakening explicit requests", async () => {
  const db = new Database(":memory:");
  try {
    for (const row of cases) {
      const current = new Set(row.current), built: string[][] = [], passes = row.passes.map(pass => ({ ...pass, selected: new Set(pass.selected) }));
      const expected = db.query(`select json_group_array(json(selected)) as passes from (
        select (select json_group_array(value) from json_each(p.value, '$.selected') where ?2 or json_extract(p.value, '$.freshLane') or value not in (select value from json_each(case when cast(p.key as integer)=0 then ?3 else ?4 end))) selected
        from json_each(?1) p
      ) where json_array_length(selected)>0`).get(JSON.stringify(row.passes), Number(row.pinned), JSON.stringify(row.current), JSON.stringify([...row.current, ...row.afterFirst])) as { passes: string };
      await runPlaygroundComponentPassesV1(passes, row.pinned, selected => new Set([...selected].filter(id => !current.has(id))), async selected => {
        built.push([...selected]);
        if (built.length === 1) for (const id of row.afterFirst) current.add(id);
      });
      expect(built, row.name).toEqual(row.built);
      expect(built, row.name).toEqual(JSON.parse(expected.passes));
    }
  } finally { db.close(); }
});

test("a failed pass prevents later rechecks and builds", async () => {
  const seen: string[] = [], failure = Error("build failed");
  await expect(runPlaygroundComponentPassesV1(
    [{ selected: new Set(["beams"]), freshLane: false }, { selected: new Set(["slabs"]), freshLane: false }],
    false,
    selected => { seen.push(...selected); return selected; },
    async () => { throw failure; },
  )).rejects.toBe(failure);
  expect(seen).toEqual(["beams"]);
});
