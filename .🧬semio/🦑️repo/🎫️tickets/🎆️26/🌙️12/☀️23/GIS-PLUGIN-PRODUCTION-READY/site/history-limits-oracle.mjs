import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv from "ajv";

const root = "🧰️framework/🔨️modules/📡️replication/⚙️codec/🎟️history-limits";
const source = readFileSync(`${root}/🦀️.rs`, "utf8");
const schema = JSON.parse(readFileSync(`${root}/🧬️schema/🔣️.json`, "utf8"));
const fixture = JSON.parse(readFileSync(`${root}/🧪️tests/🔣️.json`, "utf8"));
const declarations = [...source.matchAll(/pub const MAXIMUM_FIELDS\s*:\s*u32\s*=\s*([0-9_]+)/g)];
assert.equal(declarations.length, 1);
const limit = Number(declarations[0][1].replaceAll("_", ""));
const validatePolicy = new Ajv().compile(schema.definitions.Policy);
assert.ok(validatePolicy(fixture.policy), JSON.stringify(validatePolicy.errors));
assert.equal(limit, fixture.policy.maximumFields);
assert.match(source, /maximum_fields:\s*Self::MAXIMUM_FIELDS/);
for (const row of fixture.cases) assert.equal(row.fields <= limit, row.accepted);
assert.match(source, /HISTORY_MAXIMUM_LIST_ITEMS:\s*u32\s*=\s*100_000/);
console.log(`History field limit ${limit} and list-item policy validated with Ajv`);
