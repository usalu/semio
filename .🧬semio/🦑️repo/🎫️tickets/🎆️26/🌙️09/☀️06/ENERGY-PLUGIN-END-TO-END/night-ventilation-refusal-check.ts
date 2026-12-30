/** 🧭️ Checks the source refusal contract against the authored BESTEST models. */
import {strict as assert} from "node:assert";
import {resolve} from "node:path";
import Ajv from "ajv";
import examples from "./release-cut-examples.json" with {type: "json"};

const root = resolve(import.meta.dir, "../../../../../../..");
const modelRoot = resolve(root, examples.directory);
const leaf = resolve(modelRoot, "../../🚪️io/📤️export/🧵️serializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any");
const rows = await Bun.file(resolve(leaf, "🧪️tests/🔬️unit/night-ventilation-refusal.json")).json();
const validate = new Ajv().compile({type: "array", items: {type: "object", required: ["case", "refuse"], additionalProperties: false,
  properties: {case: {enum: ["600", "650", "950"]}, refuse: {type: "boolean"}}}, minItems: 3, maxItems: 3, uniqueItems: true});
assert.ok(validate(rows));

const encoder = await Bun.file(resolve(leaf, "🧬️encoder/🦀️.rs")).text();
const bridge = await Bun.file(resolve(leaf, "🌉️bridge/🦀️.rs")).text();
const code = encoder.match(/notice\(\s*"([^"]+)",\s*"MechanicalVentilation"/u)?.[1];
const suffix = bridge.match(/\.ends_with\("(-unsupported)"\)/u)?.[1];
assert.ok(suffix);
for (const row of rows as {case: string; refuse: boolean}[]) {
  const model = await Bun.file(resolve(modelRoot, `🏛️bestest-${row.case}`, "🔋️model.json")).json();
  const ventilation = model.mechanical_ventilations.length > 0;
  assert.equal(ventilation, row.refuse, `BESTEST ${row.case} ventilation custody`);
  assert.equal(ventilation && code?.endsWith(suffix) === true, row.refuse, `BESTEST ${row.case} text export refusal`);
}
console.log(`Checked ${rows.length} EnergyPlus export refusal cases against authored models and bridge source`);
