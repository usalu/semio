import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { createRequire } from "node:module";

const Ajv = createRequire(import.meta.url)("ajv");

const base = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base";
const xml = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml";
const leaf = join(base, "🧬️schema/🧬️mutations/🧊️set-worksheet-pane");
const read = (path) => JSON.parse(readFileSync(path, "utf8"));
const walk = (path) => readdirSync(path, { withFileTypes: true }).flatMap((entry) => entry.isDirectory() ? walk(join(path, entry.name)) : [join(path, entry.name)]);
const ajv = new Ajv({ strict: false, allErrors: true });
ajv.addSchema(read(join(base, "🧬️schema/🧬️mutations/🧭️cell-vacancy-address/🔣️.json")));
for (const path of walk(xml).filter((path) => path.endsWith(".json"))) {
  let value;
  try { value = read(path); } catch { continue; }
  if (value.$id && !ajv.getSchema(value.$id)) ajv.addSchema(value);
}
const validate = ajv.compile(read(join(leaf, "🧬️schema/🔣️.json")));
const fixture = read(join(leaf, "wire-fixture.json"));
const invalid = [{ ...fixture.valid[0], workbookViewId: -1 }, { ...fixture.valid[0], freeze: "true" }];
for (const [expected, values] of [[true, fixture.valid], [false, invalid]]) {
  for (const [index, value] of values.entries()) {
    if (validate(value) !== expected) throw new Error(`case ${expected}/${index}: ${ajv.errorsText(validate.errors)}`);
  }
}
console.log(`Ajv passed ${fixture.valid.length} valid and ${invalid.length} invalid pane wire cases`);
