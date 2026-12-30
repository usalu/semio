import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";

const path = process.argv[2];
const { cases } = JSON.parse(readFileSync(path, "utf8"));
const database = new Database(":memory:", { strict: true });
const adjacent = database.query(`
    with pages as (
        select key as position, value as id,
               lead(value) over (order by key) as following,
               lag(value) over (order by key) as preceding
        from json_each($pages)
    )
    select following as next, preceding as previous from pages
    where id = $active or (position = 0 and not exists (select 1 from pages where id = $active))
`);
for (const { pages, active, next, previous } of cases) {
    const actual = adjacent.get({ pages: JSON.stringify(pages), active }) ?? { next: null, previous: null };
    assert.deepEqual(actual, { next, previous }, `Pages ${pages.join(", ")} at ${active}`);
}
console.log(`SQLite confirmed ${cases.length} page navigation cases`);
