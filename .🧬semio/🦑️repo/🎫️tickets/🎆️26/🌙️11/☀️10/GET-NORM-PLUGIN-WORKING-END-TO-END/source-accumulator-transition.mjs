import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { DatabaseSync } from "node:sqlite";
import { resolve } from "node:path";
const require = createRequire(resolve("package.json"));
const Ajv = require("ajv/dist/2020");
const schema = JSON.parse(await readFile(new URL("./source-accumulator-transition.schema.json", import.meta.url), "utf8"));
const rows = JSON.parse(await readFile(new URL("./source-accumulator-transition.json", import.meta.url), "utf8"));
const validator = new Ajv({ strict: false });
if (!validator.validate(schema, rows)) throw Error(JSON.stringify(validator.errors));
const keys = ["confirmed", "accepted", "sameIssuer", "pending", "sameOrdinal", "unrefused", "grant", "fits"];
const database = new DatabaseSync(":memory:");
const query = database.prepare("SELECT CASE WHEN ? AND ? AND ? AND ? AND ? AND ? AND ? AND ? AND ? + ? <= 15 THEN ? + ? ELSE ? END AS total, CASE WHEN ? AND ? AND ? AND ? AND ? AND ? AND ? AND ? AND ? + ? <= 15 THEN 1 ELSE 0 END AS applied");
let count = 0;
for (const row of rows) {
  const flags = keys.map(key => Number(row[key]));
  for (const before of [0, 7, 15]) for (const delta of [0, 7, 15]) {
    const result = query.get(...flags, before, delta, before, delta, before, ...flags, before, delta);
    const applied = row.accept && before + delta <= 15;
    if (result.applied !== Number(applied) || result.total !== (applied ? before + delta : before)) throw Error(JSON.stringify({ row, before, delta, result }));
    count++;
  }
}
database.close();
console.log("Checked " + count + " receipt transitions.");
