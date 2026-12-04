/** 🧪️ Checks console classification against neutral examples and an independent JSON Schema oracle. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { isIoConsoleFault } from "./io-console-fault.mjs";

const require = createRequire(resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs"));
const Ajv = require("ajv");
const schema = { type: "object", required: ["type", "text", "fault"], properties: { type: { type: "string" }, text: { type: "string" }, fault: { type: "boolean" } }, if: { properties: { type: { const: "debug" }, text: { type: "string", pattern: "^input #[0-9]+ setCamera refused: dispatch-failed \\(tick window=drawing-composite\\) — interactive-job[.]cancelled$" } } }, then: { properties: { fault: { const: false } } }, else: { if: { anyOf: [{ properties: { type: { enum: ["warning", "error"] } } }, { properties: { text: { type: "string", pattern: "refused:|dispatch-failed|undeclared|import-failed|export-failed" } } }] }, then: { properties: { fault: { const: true } } }, else: { properties: { fault: { const: false } } } } };
const validate = new Ajv().compile(schema);
const cases = JSON.parse(readFileSync(new URL("./io-console-cases.json", import.meta.url), "utf8"));
for (const row of cases) {
  assert(validate(row), `${row.name}: ${JSON.stringify(validate.errors)}`);
  assert.equal(isIoConsoleFault(row.type, row.text), row.fault, row.name);
}
console.log(`Passed ${cases.length} console classification cases with Ajv oracle`);
