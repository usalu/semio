import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import fixture from "./media-field-initialization-cases.json";

const [path] = process.argv.slice(2);
if (!path) throw Error("Pass the MediaTransfers source path");
const source = readFileSync(path, "utf8");
const fields = source.match(/^pub struct MediaTransfers<[^>]+> \{([\s\S]*?)^\}/m)?.[1];
const staged = source.match(/original_empty_fields!\(EMPTY_FIELDS,[^;]+;([\s\S]*?)^    \);/m)?.[1];
const placement = source.match(/pub unsafe fn initialize_field_at[\s\S]*?(?=^    pub async fn)/m)?.[0];
assert.ok(fields && staged && placement, fixture.owner);
const declarations = Array.from(fields.matchAll(/^    pub (\w+)\s*:/gm), row => row[1]!);
const absent = Array.from(staged.matchAll(/^        (\w+)\s*=\s*(.+),$/gm), row => [row[1]!, row[2]!] as const);
const custom = [
  ...Array.from(placement.matchAll(/addr_of_mut!\(\(\*target\)\.(\w+)\)/g), row => row[1]!),
  ...Array.from(placement.matchAll(/=>place_registry!\((\w+)\)/g), row => row[1]!),
];
const initialized = [...absent.map(([name]) => name), ...custom];
assert.equal(declarations.length, fixture.expectedDeclarations);
assert.deepEqual(declarations.filter(name => !initialized.includes(name)), []);
assert.equal(initialized.length, fixture.expectedStagedFields);
for (const name of fixture.absentOnOpen) assert.equal(new Map(absent).get(name), "None", name);
console.log(JSON.stringify({ owner: fixture.owner, initialized: initialized.length, absentOnOpen: fixture.absentOnOpen }));
