import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";

const [root, operationDir] = process.argv.slice(2);
const require = createRequire(join(root, "package.json"));
const Ajv = require("ajv");
const read = path => JSON.parse(readFileSync(path, "utf8"));
const xml = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/🔣️.json";
const ajv = new Ajv({ strict: false }).addSchema(read(join(root, xml)));
const validate = ajv.compile(read(join(operationDir, "🧬️schema/🔣️.json")));
const fixture = read(join(operationDir, "🧪️tests/🔣️.json"));
const operation = { mutation: "setCalculationProperties", partPath: "xl/workbook.xml" };
for (const row of fixture) {
  const name = row.namespace ? "s:calcPr" : "calcPr";
  const attrs = Object.entries(row.result).map(([name, value]) => ({ name, value }));
  assert.ok(validate({ ...operation, node: { kind: "element", name, attrs, children: [] } }), ajv.errorsText(validate.errors));
}
assert.ok(validate(operation), ajv.errorsText(validate.errors));
assert.ok(!validate({ ...operation, partPath: "" }));
assert.ok(!validate({ ...operation, index: -1 }));
console.log(`${fixture.length} calculation-property rows and inverse payload matched the published schema`);
