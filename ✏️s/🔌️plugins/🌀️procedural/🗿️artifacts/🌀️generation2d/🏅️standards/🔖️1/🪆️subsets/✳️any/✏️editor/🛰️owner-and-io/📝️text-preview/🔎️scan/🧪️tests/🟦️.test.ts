import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020.js";
import cases from "./🔣️cases.json";
import schema from "./🔣️cases.schema.json";

test("Text scan fixture agrees with SQLite and the shared schema", () => {
  const validate = new Ajv2020().compile(schema);
  expect(validate(cases)).toBe(true);
  const db = new Database(":memory:");
  try {
    const select = db.query(`select distinct json_extract(o.value, '$.handle') as handle
      from json_each(?1) o
      where json_extract(o.value, '$.schema') = 'draw.drawing'
        and json_extract(o.value, '$.kind') = 'text'
        and not exists (select 1 from json_each(?2) e where e.value = json_extract(o.value, '$.handle'))
      order by handle`);
    for (const row of cases.cases) {
      const handles = (select.all(JSON.stringify(row.outputs), JSON.stringify(row.existing)) as { handle: string }[]).map((value) => value.handle);
      expect(handles).toEqual([...row.expected].sort());
      expect(row.cancelBeforePublish ? [] : handles).toEqual([...row.published].sort());
    }
  } finally {
    db.close();
  }
});
