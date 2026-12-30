/** 🧪️ Tests predecessor-shaped snapshot omissions against the actual candidate schemas. */
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {strict as assert} from "node:assert";
import Ajv from "ajv";
const root = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any";
const framework = "🧰️framework/🔨️modules/🧬️schema/🗿️artifact-reference";
const read = (file: string) => JSON.parse(readFileSync(file, "utf8"));
const ajv = new Ajv({strict: false, allErrors: true});
for (const file of ["🔣️.json", "📦️blob/🧬️schema/🔣️.json", "🔗️link/🧬️schema/🔣️.json"]) ajv.addSchema(read(join(framework, file)));
for (const file of ["📸️snapshot/⚡️model/🔣️.json", "📸️snapshot/🌧️portable-weather/🔣️.json"]) ajv.addSchema(read(join(root, "🧬️schema", file)));
const validate = ajv.compile(read(join(root, "🧬️schema/📸️snapshot/🔣️.json")));
const current = read(join(root, "🧪️tests/🧫️fixtures/🌬️central-air/🔣️.json"));
assert(validate(current), JSON.stringify(validate.errors));
const oldShape = structuredClone(current); delete oldShape.portableWeather; delete oldShape.model.air_system_designs;
assert(!validate(oldShape));
const missing = validate.errors!.filter(error => error.keyword === "required").map(error => `${error.instancePath}/${error.params.missingProperty}`);
assert(missing.includes("/portableWeather")); assert(missing.includes("/model/air_system_designs"));
console.log("Ajv accepts current authored snapshot and rejects predecessor-shaped omissions", missing);
