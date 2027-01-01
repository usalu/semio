/** 🔬️ Independently checks the neutral exact identity tuple with Ajv and Lodash. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
import isEqual from "lodash/isEqual.js";
import schema from "./cases.schema.json";
const validate = new Ajv().compile(schema);
const keys = ["snapshot", "row", "generation", "revision", "incarnation", "asset", "alias"] as const;
const lines = (await readFile(new URL("./cases.tsv", import.meta.url), "utf8")).trim().split("\n");
for (const line of lines) {
  const [id, ...columns] = line.split("|");
  assert.equal(columns.length, 8);
  assert.ok(columns.slice(0, 7).every(value => value === "0" || value === "1"));
  const values = columns.slice(0, 7).map(value => value === "1");
  const entry = { id, ...Object.fromEntries(keys.map((key, index) => [key, values[index]])), expected: columns[7] };
  assert.ok(validate(entry), JSON.stringify(validate.errors));
  assert.equal(isEqual(values, Array(7).fill(true)) ? "ready" : "refused", entry.expected, id);
}
console.log(`Ajv/Lodash identity oracle: ${lines.length} neutral cases agree`);
