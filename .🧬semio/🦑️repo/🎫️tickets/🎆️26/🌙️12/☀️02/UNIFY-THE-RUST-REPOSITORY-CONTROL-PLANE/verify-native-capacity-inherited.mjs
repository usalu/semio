import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [root, ajv] = process.argv.slice(2);
const { default: Ajv } = await import(pathToFileURL(ajv).href);
const gate = resolve(root, "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate");
const load = (path) => JSON.parse(readFileSync(path, "utf8"));
const { definitions } = load(resolve(gate, "📜️receipt/🤝️borrow/🧬️schema/🔣️.json"));
const rows = load(resolve(gate, "🚪️selection/🧪️tests/inherited.json"));
const validate = new Ajv({ strict: true }).compile({ definitions, $ref: "#/definitions/Case" });
for (const row of rows) {
  assert.equal(validate(row), true, JSON.stringify(validate.errors));
  const launch = row.readiness && !row.cancelled && !row.fresh && row.memory <= 64
    && row.grant === "borrow-1234" && row.plan === "physical";
  assert.equal(launch, row.launched, row.mode);
  assert.equal(launch && !row.replaced ? (row.preempt ? 75 : 7) : null, row.exit, row.mode);
}
console.log("Inherited capacity schema/lifecycle oracle passed " + rows.length + " cases.");
