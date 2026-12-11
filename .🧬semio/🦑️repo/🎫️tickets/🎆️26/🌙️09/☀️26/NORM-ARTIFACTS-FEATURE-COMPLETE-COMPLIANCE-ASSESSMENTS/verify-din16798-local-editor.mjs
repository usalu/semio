// 🧪️ Independent AJV verification of the local evidence editing shapes.
import Ajv from "ajv";
import { readFileSync } from "node:fs";
const fixture = JSON.parse(readFileSync("✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface/🪟️visual-windows/🧾️properties/🧪️tests/🔬️unit/🌡️local-comfort.json", "utf8"));
const names = ["headAirTemperatureC", "ankleAirTemperatureC", "floorSurfaceTemperatureC", "warmCeilingAsymmetryK", "coolWallAsymmetryK", "coolCeilingAsymmetryK", "warmWallAsymmetryK"];
const schema = { type: "object", properties: { occupiedZoneBasis: { type: "string" }, ...Object.fromEntries(names.map(name => [name, { type: ["number", "null"] }])) }, required: ["occupiedZoneBasis", ...names], additionalProperties: false };
const validate = new Ajv({ strict: true, allowUnionTypes: true }).compile(schema);
const initial = { occupiedZoneBasis: "", ...Object.fromEntries(names.map(name => [name, null])) };
for (const [stage, value] of [["add", initial], ["edit", fixture.record], ["clear", { ...fixture.record, headAirTemperatureC: null }]]) {
  if (!validate(value)) throw Error(JSON.stringify(validate.errors));
  process.stdout.write(`${stage}: valid\n`);
}
if (validate({ ...initial, headAirTemperatureC: "24" })) throw Error("non-numeric measurement accepted");
process.stdout.write("invalid: rejected\n");
