/** 🧪 Checks neutral chooser cases and the exact frozen-source patch anchors. */
import { readFile } from "node:fs/promises";
import Ajv from "ajv/dist/2020.js";
import schema from "./ifc-draft-history-chooser.schema.json";
import cases from "./ifc-draft-history-chooser-cases.json";
import patch from "./ifc-draft-history-chooser-patches.json";
const validate = new Ajv({ strict: false }).compile(schema);
if (!validate(cases)) throw Error(JSON.stringify(validate.errors));
const base = new URL("./🗑️generated/ifc-slab-multicut-source/", import.meta.url);
const sources: Record<string, string> = { app: await readFile(new URL("0.proposed", base), "utf8"), html: await readFile(new URL("8.proposed", base), "utf8") };
for (const change of patch.changes) {
  const source = sources[change.file];
  if (!source || source.split(change.oldText).length !== 2) throw Error("Missing or ambiguous anchor: " + change.oldText.slice(0, 80));
  sources[change.file] = source.replace(change.oldText, change.newText);
}
new Bun.Transpiler({ loader: "ts" }).transformSync(sources.app!);
console.log("Chooser schema, patch anchors and TypeScript syntax validated");
