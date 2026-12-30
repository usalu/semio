import { readFileSync } from "node:fs";
import Ajv from "ajv";

const schema = JSON.parse(readFileSync(new URL("handoff.schema.json", import.meta.url), "utf8"));
const cases = JSON.parse(readFileSync(new URL("handoff.cases.json", import.meta.url), "utf8"));
const validate = new Ajv({ allErrors: true, strict: true }).compile(schema);
if (!validate(cases)) throw new Error(JSON.stringify(validate.errors));
for (const invalid of [
  { ...cases, version: 2 },
  { ...cases, extra: true },
  { version: 1, cases: [{ id: "invalid", steps: [{ event: "forged_grant", expect: { ok: true, owner: "local", output: "none" } }] }] },
]) if (validate(invalid)) throw new Error("Malformed contract unexpectedly accepted");
console.log(`Ajv accepted ${cases.cases.length} cases and rejected malformed examples`);
