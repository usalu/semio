import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
const schema = JSON.parse(readFileSync(new URL("./hub-singleton-cut-witness-proposal-dec13.schema.json", import.meta.url), "utf8"));
const corpus = JSON.parse(readFileSync(new URL("./hub-singleton-cut-witness-cases-dec13.json", import.meta.url), "utf8"));
const validate = new Ajv({strict:true}).compile(schema);
test("proposal requires an exact cut and witnessed package tuple", () => {
 for (const row of corpus.cases) {
  expect(validate(row.witness), row.id).toBe(true);
  const actual = row.witness.sourceCutDigest === row.expectedCut && JSON.stringify(row.witness) === JSON.stringify(row.expected);
  expect(actual, row.id).toBe(row.accepted);
 }
});
