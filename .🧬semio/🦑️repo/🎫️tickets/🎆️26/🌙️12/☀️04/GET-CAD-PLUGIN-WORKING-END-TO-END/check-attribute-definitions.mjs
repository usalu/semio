// 🏷️ Checks that every attribute a CAD construction tool commits has a definition: `node <this file> [module folder ...]` from the repository root.
import { execFileSync } from "node:child_process";
import { createRequire } from "node:module";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
const require = createRequire(join(process.cwd(), "package.json"));
const Ajv = require("ajv").default;
const ticket = dirname(fileURLToPath(import.meta.url));
const cad = "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad";
const editor = join(cad, "🏅️standards/🔖️1/🪆️subsets/✳️any");
const assets = join(editor, "📚️examples/🖼️assets/🏗️modelDefinitions");
const read = (path) => JSON.parse(readFileSync(path, "utf8"));
const list = (path) => (existsSync(path) ? readdirSync(path).filter((name) => name.endsWith(".json")) : []);
const validate = new Ajv({ strict: false }).compile(read(join(cad, "🏷️attribute-spec/🧬️schema/🔣️.json")));
const catalogs = readdirSync(join(editor, "✏️editor/🗂️catalog")).map((name) => readFileSync(join(editor, "✏️editor/🗂️catalog", name, "🦀️.rs"), "utf8")).join("\n");
const problems = [];
const ids = new Set();
const modules = process.argv.length > 2 ? process.argv.slice(2) : readdirSync(assets);
const defined = new Map();
let definitions = 0;
for (const module of modules) {
  const manifest = read(join(assets, module, "🔣️modelDefinition.json"));
  const fields = new Map();
  for (const name of list(join(assets, module, "🏷️attributeDefinitions"))) {
    const where = `${module}/🏷️attributeDefinitions/${name}`;
    const spec = read(join(assets, where));
    definitions++;
    if (!validate(spec)) problems.push(`${where}: ${validate.errors[0].instancePath} ${validate.errors[0].message}`);
    if (ids.has(spec.id)) problems.push(`${where}: id ${spec.id} used twice`);
    ids.add(spec.id);
    if (spec.id !== `${manifest.id}.${spec.field?.toLowerCase()}`) problems.push(`${where}: id ${spec.id} does not name ${manifest.id} and ${spec.field}`);
    if (spec.value.kind === "number" && !(spec.value.minimum < spec.value.maximum)) problems.push(`${where}: empty range`);
    for (const option of spec.value.optionLabels ? spec.value.options : []) if (!spec.value.optionLabels[option]) problems.push(`${where}: option ${option} has no label`);
    if (!catalogs.includes(`/${where}"`)) problems.push(`${where}: not embedded by a catalog`);
    fields.set(spec.field, spec.value);
  }
  if (fields.size && !manifest.kinds.includes("attribute")) problems.push(`${module}: manifest kinds lack "attribute"`);
  defined.set(module, fields);
}
const accepts = (spec, value) =>
  spec.kind === "number" ? Number.isFinite(value) && value >= spec.minimum && value <= spec.maximum && (!spec.integer || Number.isInteger(value))
  : spec.kind === "string" ? typeof value === "string" && (!spec.options || spec.options.includes(value))
  : spec.kind === "boolean" ? typeof value === "boolean"
  : spec.kind === "vector" ? Array.isArray(value) && value.length === spec.length && value.every(Number.isFinite)
  : spec.kind === "record" ? typeof value === "object" && value !== null
  : spec.variants.some((variant) => accepts(variant, value));
const thirdParty = (spec) =>
  spec.kind === "number" ? { type: spec.integer ? "integer" : "number", minimum: spec.minimum, maximum: spec.maximum }
  : spec.kind === "string" ? { type: "string", ...(spec.options ? { enum: spec.options } : {}) }
  : spec.kind === "vector" ? { type: "array", items: { type: "number" }, minItems: spec.length, maxItems: spec.length }
  : { type: spec.kind };
for (const { spec, value, valid } of read(join(cad, "🏷️attribute-spec/🧪️tests/🧫️fixtures/🔣️.json")).cases) {
  if (accepts(spec, value) !== valid || new Ajv({ strict: false }).compile(thirdParty(spec))(value) !== valid) problems.push(`fixture: ${JSON.stringify(spec)} ${JSON.stringify(value)}`);
}
let committed = 0;
for (const module of modules) {
  for (const name of list(join(assets, module, "🕹️interactions"))) {
    for (const key of Object.keys(read(join(assets, module, "🕹️interactions", name)).commit?.operation?.params?.attributes?.fields ?? {})) {
      committed++;
      if (!defined.get(module).has(key)) problems.push(`${module}/${name}: attribute ${key} has no definition`);
    }
  }
}
let values = 0;
const runs = join(ticket, "interaction-scripts");
for (const runner of readdirSync(runs).filter((name) => name.endsWith("-run.sh"))) {
  const prefix = runner.slice(0, -"run.sh".length);
  for (const [, tool, path] of readFileSync(join(runs, runner), "utf8").matchAll(/^run (\S+) "([^"]+)"/gm)) {
    const module = path.split("/")[0];
    if (!defined.has(module)) continue;
    for (const script of readdirSync(runs).filter((name) => name.startsWith(`${prefix}${tool}-`) && name.endsWith(".json"))) {
      const output = execFileSync("python3", ["-I", join(ticket, "simulate-interaction.py"), join(assets, path), "--scene", join(runs, `${prefix}scene.json`), "--script", join(runs, script)], { encoding: "utf8" });
      for (const [, body] of output.matchAll(/^\s+attributes = (\{.*\})$/gm)) {
        const record = JSON.parse(body.replace(/([{,] ?)([A-Za-z]\w*):/g, '$1"$2":').replace(/(\d)\.(?=[,\]}])/g, "$1"));
        for (const [key, value] of Object.entries(record)) {
          values++;
          const spec = defined.get(module).get(key);
          if (spec && !accepts(spec, value)) problems.push(`${script}: ${key} = ${JSON.stringify(value)} is outside its definition`);
        }
      }
    }
  }
}
console.log(`attribute definitions: ${definitions} read, ${committed} committed keys and ${values} simulated values checked, ${problems.length} problems`);
for (const problem of [...new Set(problems)]) console.log(`  ${problem}`);
process.exit(problems.length ? 1 : 0);
