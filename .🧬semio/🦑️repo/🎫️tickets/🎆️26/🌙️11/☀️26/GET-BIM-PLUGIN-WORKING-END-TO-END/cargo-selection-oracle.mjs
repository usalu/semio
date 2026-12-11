import Ajv from "ajv";
import { readFileSync } from "node:fs";

const root = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/";
const schema = JSON.parse(readFileSync(root + "🏃️run/🦀️cargo-phases/🔣️.json", "utf8"));
const rows = JSON.parse(readFileSync(root + "🧪️tests/cargo-selection-vectors.json", "utf8")).selections;
const validate = new Ajv({ strict: false }).compile(schema.definitions.Selection);
for (const row of rows) if (validate(row.arguments) !== row.accepted) throw Error(row.name);
console.log(`${rows.length} selection cases match Ajv`);
