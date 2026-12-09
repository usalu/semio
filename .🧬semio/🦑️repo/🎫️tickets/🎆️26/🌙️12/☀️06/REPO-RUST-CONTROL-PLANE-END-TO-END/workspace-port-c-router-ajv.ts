import Ajv from "ajv";
import { readFileSync } from "node:fs";
const read = (path: string) => JSON.parse(readFileSync(path, "utf8"));
const L = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const pairs: [string, string][] = [
  [`${L}/🎛️commands/🧬️schema/🧪️tests/🧫️fixtures/🛠️gates/🧬️schema/🔣️.json`, `${L}/🎛️commands/🧬️schema/🧪️tests/🧫️fixtures/🛠️gates/🔣️.json`],
  [`${L}/🏗️build/📊️reporting/🧪️tests/🧫️fixtures/📝️encoding/🧬️schema/🔣️.json`, `${L}/🏗️build/📊️reporting/🧪️tests/🧫️fixtures/📝️encoding/🔣️.json`],
];
let failed = false;
for (const [schemaPath, dataPath] of pairs) {
  const validate = new Ajv({ strict: false }).compile(read(schemaPath));
  const ok = validate(read(dataPath));
  console.log(ok ? "valid  " : "INVALID", dataPath.split("/").slice(-3).join("/"), ok ? "" : JSON.stringify(validate.errors?.slice(0, 3)));
  failed ||= !ok;
}
process.exit(failed ? 1 : 0);
