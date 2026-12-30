import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Database } from "bun:sqlite";

const tender = new URL("../../../../../../../✏️s/🔌️plugins/📑️tender/", import.meta.url);
const { layout } = await import(new URL("formats/pages.ts", tender));
const read = async path => JSON.parse(await readFile(new URL(path, tender), "utf8"));
const source = await read("formats/tests/tender.json");
const cases = await read("🧪️tests/native-layout-story-extent.json");
const { commercial, ...base } = source;
const sample = base.items.find(row => row.kind === "item");
const db = new Database(":memory:");
db.exec("create table story(id text primary key) strict");
const add = db.query("insert into story values (?)");
const count = db.query("select count(*) as rows from story");
for (const law of cases) {
  const items = Array.from({ length: law.positions }, (_, i) => {
    const { provisional, group, variant, ...fields } = sample;
    return { ...fields, id: "line-" + i, code: String(i).padStart(4, "0") };
  });
  const result = layout({ ...base, items }, false);
  assert.ok(new TextEncoder().encode(JSON.stringify(result)).byteLength <= law.maximumSourceBytes);
  db.exec("delete from story");
  db.transaction(stories => { for (const story of stories) add.run(story.id); })(result.stories);
  assert.equal(count.get().rows, law.stories);
  assert.equal(law.stories, law.headerStories + law.positions * law.storiesPerPosition + law.totalsStories);
  const bytes = db.query(`with recursive capacity(n) as (
    select 1 union all select n * 2 from capacity where n < 2 * ?
  ) select max(n) as slots from capacity`).get(law.stories);
  assert.equal(bytes.slots, law.indexSlots);
}
db.close();
console.log(cases.length + " retained story extent matched the reference Layout writer and SQLite oracle");
