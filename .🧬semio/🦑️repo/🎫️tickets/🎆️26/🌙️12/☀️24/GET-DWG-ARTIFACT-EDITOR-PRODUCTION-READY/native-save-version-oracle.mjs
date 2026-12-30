import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { DatabaseSync } from "node:sqlite";

const db = new DatabaseSync(":memory:");
const witness = db.prepare("SELECT cast(? AS BLOB) = cast(upper(?) AS BLOB) AS matches");
const rows = (await readFile(process.argv[2], "utf8")).trim().split("\n").slice(1);
for (const row of rows) {
  const [declared, source, matches] = row.split(",");
  assert.equal(Boolean(witness.get(source, declared).matches), matches === "true", row);
}
console.log("SQLite verified " + rows.length + " exact native version declarations");
