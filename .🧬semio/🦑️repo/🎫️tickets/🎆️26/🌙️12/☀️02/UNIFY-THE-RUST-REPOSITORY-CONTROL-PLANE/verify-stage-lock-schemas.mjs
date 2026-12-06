import {readFileSync} from "node:fs";
import {join} from "node:path";
import {createRequire} from "node:module";

const [modules, stage] = process.argv.slice(2);
const exported = createRequire(import.meta.url)(join(modules, "ajv"));
const ajv = new (exported.default ?? exported)({strict: true, allErrors: true});
const read = path => JSON.parse(readFileSync(path, "utf8"));
for (const name of ["plan", "execution", "noop", "ingress"]) {
  const validate = ajv.compile(read(join(stage, "🧬️schema", name + ".json")));
  const fixture = read(join(stage, "🧪️tests", name + ".json"));
  if (!validate(fixture)) throw new Error(ajv.errorsText(validate.errors));
  console.log(name, fixture.cases.length);
}
const bounds = read(join(stage, "🧬️schema", "native.json"));
const values = Object.fromEntries(Object.entries(bounds.properties).map(([key, value]) => [key, value.const]));
if (!ajv.validate(bounds, values)) throw new Error(ajv.errorsText(ajv.errors));
console.log("native observation limits", values);
