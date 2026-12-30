import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Database } from "bun:sqlite";

const fixture = new URL("../../../../../../../✏️s/🔌️plugins/📑️tender/🧪️tests/native-layout-story-lookup.json", import.meta.url);
const { stories, queries } = JSON.parse(await readFile(fixture, "utf8"));
const db = new Database(":memory:");
db.exec("create table story(position integer primary key, id text collate binary unique not null) strict");
const add = db.query("insert into story values (?, ?)");
db.transaction(() => stories.forEach((id, index) => add.run(index, id)))();
const select = db.query("select position from story where id = ?");
for (const { id, index } of queries) assert.equal(select.get(id)?.position ?? null, index);
db.close();
console.log(queries.length + " exact Layout story lookups matched the SQLite binary-collation oracle");
