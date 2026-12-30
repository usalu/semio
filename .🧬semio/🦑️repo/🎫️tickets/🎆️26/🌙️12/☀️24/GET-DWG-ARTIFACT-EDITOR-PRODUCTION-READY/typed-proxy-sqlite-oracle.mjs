import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { strict as assert } from "node:assert";
const fixture = JSON.parse(readFileSync(new URL("./typed-proxy-graphics.json", import.meta.url), "utf8"));
const db = new Database(":memory:");
db.exec("CREATE TABLE graphics (id TEXT PRIMARY KEY, graphic BLOB CHECK(graphic IS NULL OR typeof(graphic) = 'blob'))");
const insert = db.query("INSERT INTO graphics VALUES (?, ?)");
const read = db.query("SELECT typeof(graphic) AS type, length(graphic) AS length, hex(graphic) AS hex FROM graphics WHERE id = ?");
for (const c of fixture.cases.slice(0, 3)) {
  insert.run(c.id, c.graphic === null ? null : Uint8Array.from(c.graphic));
  const row = read.get(c.id);
  assert.equal(row.type, c.graphic === null ? "null" : "blob");
  assert.equal(row.length, c.graphic?.length ?? null);
  assert.equal(row.hex, c.graphic === null ? "" : Buffer.from(c.expected).toString("hex").toUpperCase());
}
const c = fixture.cases.find(c => c.id === "unrelated-edit");
insert.run(c.id, Uint8Array.from(c.graphic));
db.exec("UPDATE graphics SET graphic = X'F0' WHERE id = 'present-binary'");
assert.equal(read.get(c.id).hex, Buffer.from(c.expected).toString("hex").toUpperCase());
assert.throws(() => insert.run("bad-type", "text"));
db.close();
console.log("SQLite primitive oracle: absent, empty, binary, unrelated-row update, and type constraint passed");
