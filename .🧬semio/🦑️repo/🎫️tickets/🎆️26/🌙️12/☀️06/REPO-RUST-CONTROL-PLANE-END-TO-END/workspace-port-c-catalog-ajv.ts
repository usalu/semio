// Validates the catalog fixtures against their draft-07 schemas with Ajv (third-party). Usage: bun workspace-port-c-catalog-ajv.ts <ajv-module-dir>
import { readFileSync } from "node:fs";
const Ajv = (await import(`${process.argv[2]}/dist/ajv.js`)).default;
const FIXTURES = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🧾️schema-scope-catalog/🧫️fixtures";
const read = (name: string) => JSON.parse(readFileSync(`${FIXTURES}/${name}`, "utf8"));
let failed = 0;
for (const [data, schema] of [["🔣️.json", "🧬️cases.schema.json"], ["📖️json-errors.json", "🧬️json-errors.schema.json"]]) {
  const ajv = new Ajv({ allErrors: true, strict: false });
  const validate = ajv.compile(read(schema!));
  const ok = validate(read(data!));
  if (!ok) failed += 1;
  console.log(`${data} against ${schema}: ${ok ? "valid" : JSON.stringify(validate.errors?.slice(0, 5))}`);
}
process.exit(failed);
