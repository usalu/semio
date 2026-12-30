import { readFileSync } from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";

const base = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🔎️find";
const schema = JSON.parse(readFileSync(`${base}/🧬️schema/🔣️.json`, "utf8"));
const cases = JSON.parse(readFileSync(`${base}/🧪️tests/🧫️fixtures/matches.json`, "utf8"));
const validate = new Ajv2020().compile(schema);
for (const {query, matchCase, wholeCell} of cases) if (!validate({query, matchCase, wholeCell})) throw new Error(JSON.stringify(validate.errors));
console.log(`Schema verified ${cases.length} find requests`);
