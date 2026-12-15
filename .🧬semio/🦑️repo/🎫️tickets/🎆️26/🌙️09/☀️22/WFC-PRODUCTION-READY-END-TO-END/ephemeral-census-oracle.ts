import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { strict as assert } from "node:assert";
const db = new Database(":memory:");
db.run("CREATE TABLE census (kind TEXT NOT NULL, units INTEGER NOT NULL)");
for (const line of readFileSync(new URL("./ephemeral-census.csv", import.meta.url), "utf8").trim().split("\n")) { const [kind, units] = line.split(","); db.run("INSERT INTO census VALUES (?, ?)", [kind, Number(units)]); }
assert.deepEqual(db.query("SELECT sum(units) AS total, sum(CASE WHEN kind='store' THEN units ELSE 0 END) AS store, sum(CASE WHEN kind='ephemeral' THEN units ELSE 0 END) AS ephemeral, sum(CASE WHEN kind='page' THEN units ELSE 0 END) AS page FROM census").get(), { total: 4, store: 1, ephemeral: 2, page: 1 });
db.close();
