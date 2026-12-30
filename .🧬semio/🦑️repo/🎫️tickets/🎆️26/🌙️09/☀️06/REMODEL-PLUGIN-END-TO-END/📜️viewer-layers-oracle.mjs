/** 🎚️ Checks that the persisted viewer schema accepts each independent camera and photo setting. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";

const read = async path => JSON.parse(await readFile(path, "utf8"));
const [schema, fixture] = await Promise.all(process.argv.slice(2).map(read));
const validate = new Ajv({ strict: false }).compile(schema);
for (const { valid, ...layers } of fixture.cases) {
  const { cameras, photos, ...base } = fixture.base;
  assert.equal(validate({ show: { ...base, ...layers } }), valid, JSON.stringify(layers));
}
console.log(`${fixture.cases.length} viewer visibility cases`);
