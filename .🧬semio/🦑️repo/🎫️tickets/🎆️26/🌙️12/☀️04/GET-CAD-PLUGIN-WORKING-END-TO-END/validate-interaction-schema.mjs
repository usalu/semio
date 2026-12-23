import { createRequire } from "node:module";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
const require = createRequire(join(process.cwd(), "package.json"));
const Ajv = require("ajv").default;
const root = "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad";
const validate = new Ajv({ strict: false, allErrors: false }).compile(JSON.parse(readFileSync(join(root, "🎬️interaction-spec/🧬️schema/🔣️.json"), "utf8")));
const assets = join(root, "🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions");
const json = process.argv[2] === "--json";
const files = json ? process.argv.slice(3) : readdirSync(assets, { recursive: true }).filter((name) => name.includes("🕹️interactions/") && name.endsWith(".json")).map((name) => join(assets, name));
const refused = {};
for (const file of files) {
  let document;
  try {
    document = JSON.parse(readFileSync(file, "utf8"));
  } catch {
    continue;
  }
  if (validate(document)) continue;
  const reason = validate.errors.find((e) => e.keyword !== "if") ?? validate.errors[0];
  refused[file] = `${reason.keyword} ${JSON.stringify(reason.params)} at ${reason.instancePath}`;
}
if (json) console.log(JSON.stringify(refused));
else {
  console.log(`schema: ${files.length - Object.keys(refused).length} valid, ${Object.keys(refused).length} invalid`);
  for (const [file, reason] of Object.entries(refused)) console.log(`  ${file.split("/").pop()}: ${reason}`);
}
process.exitCode = Object.keys(refused).length ? 1 : 0;
