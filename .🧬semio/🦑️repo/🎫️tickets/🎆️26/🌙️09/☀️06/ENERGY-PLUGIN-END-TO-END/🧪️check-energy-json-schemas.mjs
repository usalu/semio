/** 🧪️ Parses every JSON file of the energy plugin and checks the artifact's schemas and committed fixtures with Ajv. */
import { readFileSync, readdirSync, statSync, existsSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import Ajv from "ajv";
import Ajv2020 from "ajv/dist/2020.js";

const repo = join(dirname(fileURLToPath(import.meta.url)), "../../../../../../..");
const plugin = join(repo, "✏️s/🔌️plugins/🔋️energy");
const any = join(plugin, "🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any");
const skip = new Set(["node_modules", "target", ".cache"]);
const walk = (root) => readdirSync(root, { withFileTypes: true }).flatMap((entry) => (skip.has(entry.name) ? [] : entry.isDirectory() ? walk(join(root, entry.name)) : [join(root, entry.name)]));
const read = (path) => JSON.parse(readFileSync(path, "utf8"));
const short = (path) => relative(any, path);
const problems = new Map();
const report = (group, detail) => problems.set(group, [...(problems.get(group) ?? []), detail]);
const counts = {};
const count = (group) => (counts[group] = (counts[group] ?? 0) + 1);

const documents = new Map();
for (const path of walk(plugin).filter((path) => path.endsWith(".json"))) {
  try {
    documents.set(path, read(path));
    count("parsed");
  } catch (error) {
    report("parse", `${short(path)}: ${error.message}`);
  }
}

const options = { strict: false, allErrors: false, validateFormats: false };
const ajv07 = new Ajv(options);
const ajv2020 = new Ajv2020(options);
const engineOf = (schema) => (String(schema.$schema).includes("2020-12") ? ajv2020 : ajv07);
const schemas = [...documents].filter(([path, value]) => path.startsWith(any) && path.includes("🧬️schema") && typeof value.$schema === "string" && value.$schema.includes("json-schema.org"));
for (const [path, value] of schemas) {
  if (!value.$id) continue;
  try {
    engineOf(value).addSchema(value);
  } catch (error) {
    report("register", `${short(path)}: ${error.message}`);
  }
}
for (const path of walk(join(repo, "🧰️framework/🔨️modules/🧬️schema/🗿️artifact-reference")).filter((path) => path.endsWith("🔣️.json"))) {
  const value = read(path);
  if (value.$id && String(value.$schema).includes("draft-07") && !ajv07.getSchema(value.$id)) ajv07.addSchema(value);
}
const compiled = new Map();
for (const [path, value] of schemas) {
  try {
    const engine = engineOf(value);
    compiled.set(path, (value.$id && engine.getSchema(value.$id)) || engine.compile(value));
    count("compiled schema");
  } catch (error) {
    report("compile", `${short(path)}: ${error.message}`);
  }
}
const check = (group, schemaPath, dataPath, data = documents.get(dataPath)) => {
  const validate = compiled.get(schemaPath);
  if (!validate) return report(group, `no compiled schema ${short(schemaPath)} for ${short(dataPath)}`);
  count(group);
  if (!validate(data)) report(group, `${short(dataPath)}: ${validate.errors[0].instancePath} ${validate.errors[0].message} ${JSON.stringify(validate.errors[0].params)}`);
};

const fixtures = join(any, "🧪️tests/🧫️fixtures/🧬️mutations");
for (const path of walk(fixtures).filter((path) => path.endsWith("🦠️mutation/🔣️.json"))) {
  const vector = dirname(dirname(path));
  const kind = relative(fixtures, dirname(vector));
  const outcome = documents.get(join(vector, "🎯️outcome/🔣️.json"));
  const leaf = join(any, "🧬️schema/🧬️mutations", kind, "🧬️schema/🔣️.json");
  if (outcome.status !== "rejected") {
    check("applied payload against leaf schema", leaf, path);
    check("applied payload against aggregate schema", join(any, "🧬️schema/🧬️mutations/🔣️.json"), path);
  }
  for (const side of ["⬅️before", "➡️after"]) check("vector snapshot against snapshot schema", join(any, "🧬️schema/📸️snapshot/🧊️reference/🔣️.json"), join(vector, `📸️snapshot/${side}/🔣️.json`));
  const diff = join(vector, "🔺️diff/🔣️.json");
  if (existsSync(diff)) check("vector diff against diff schema", join(any, "🧬️schema/🔺️diff/🧊️reference/🔣️.json"), diff);
}

const catalogue = join(any, "✏️editor/🕹️interaction/🗂️catalogue");
check("catalogue", join(catalogue, "🧬️schema/🔣️.json"), join(catalogue, "🔣️.json"));
check("publication fixture", join(any, "🧵️simulation-session/🧬️schema/⛽️publication/🔣️.json"), join(any, "🧵️simulation-session/🧪️tests/🧫️fixtures/⛽️publication/🔣️.json"));
const config = join(any, "✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results/🎚️config/🧬️schema");
for (const path of [join(config, "🔣️.json"), join(config, "🧬️mutations/🔣️.json"), join(config, "🧬️mutations/🎚️set-view/🔣️.json"), join(config, "🧬️mutations/🎚️set-view/🧬️schema/🔣️.json")]) count(existsSync(path) ? "results window config files" : "missing results window config files");

console.log(JSON.stringify(counts, null, 1));
for (const [group, details] of problems) {
  console.log(`PROBLEM ${group}: ${details.length}`);
  for (const detail of details.slice(0, 12)) console.log("  ", detail);
}
process.exit(problems.size ? 1 : 0);
