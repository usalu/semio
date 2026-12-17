import Ajv from "ajv";
import { readFileSync } from "node:fs";
import assert from "node:assert/strict";

const path = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/📥️invocation-frames/🧪️tests/started-operation.json";
const fixture = JSON.parse(readFileSync(path, "utf8"));
const ajv = new Ajv();
ajv.addFormat("u64-decimal", { type: "string", validate: text => /^(0|[1-9][0-9]{0,19})$/.test(text) && BigInt(text) <= 18446744073709551615n });
const validate = ajv.compile({ type: "object", required: ["operationId", "generation"], properties: { operationId: { type: "string", format: "u64-decimal" }, generation: { type: "string", format: "u64-decimal" } } });
assert.equal(validate({ operationId: fixture.operationId, generation: fixture.generation }), true);
for (const invalid of fixture.invalid) assert.equal(validate(invalid), false);
assert.equal(validate({ operationId: "18446744073709551615", generation: "0" }), true);
console.log(`started-operation neutral oracle: ${fixture.invalid.length + 2} cases passed`);
