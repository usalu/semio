/** 🧰 Verify registered capture fixtures with Ajv and ECMAScript text rules. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";

const [owner, ajvPath] = process.argv.slice(2);
const read = async relative => JSON.parse(await readFile(owner + "/" + relative, "utf8"));
const [{ default: Ajv }, schema, rows] = await Promise.all([
  import(pathToFileURL(ajvPath).href), read("🔣️.json"), read("🧪️tests/🔣️.json"),
]);
const check = new Ajv().compile(schema);
const bounds = schema.definitions.Limits.const;
for (const row of rows) {
  let error;
  if (row.expected !== undefined) {
    const probe = row.probe;
    if (probe?.overflow) error = "limit " + bounds.probeMaximumStreamBytes;
    else if (probe?.exit !== 0 || (row.firstLine ? probe.stdout.split(/\r?\n/u, 1)[0] : probe.stdout).trim() !== row.expected) error = "failed probe";
  }
  if (error === undefined && row.main.overflow) error = "limit " + bounds.maximumStreamBytes;
  assert.equal(error, row.error);
  if (error !== undefined) continue;
  const receipt = {version: 1, status: row.main.exit ?? null, signal: row.main.timedOut ? "SIGTERM" : null, stdout: row.main.stdout ?? "", stderr: row.main.stderr ?? ""};
  assert.deepEqual(receipt, row.result);
  assert(check(receipt), JSON.stringify(check.errors));
  assert.equal(check({...receipt, extra: true}), false);
}
console.log(JSON.stringify({cases: rows.length, ajv: true}));
