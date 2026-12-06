/** 🔌 Validates the receipt schema and scope against Ajv and a JSON oracle. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";

const [schemaPath, casesPath, validatorPath] = process.argv.slice(2);
const { default: Ajv2020 } = await import(pathToFileURL(validatorPath).href);
const load = async (path) => JSON.parse(await readFile(path, "utf8"));
const validate = new Ajv2020({ strict: true }).compile(await load(schemaPath));
const fixture = await load(casesPath);
for (const { name, record, valid, accepted } of fixture.cases) {
  const shape = validate(record);
  assert.equal(shape, valid, name);
  const scope = Object.keys(fixture.workspace).every((key) => fixture.workspace[key] === record.workspace?.[key]);
  assert.equal(shape && scope, accepted, name);
}
console.log(JSON.stringify({ cases: fixture.cases.length }));
