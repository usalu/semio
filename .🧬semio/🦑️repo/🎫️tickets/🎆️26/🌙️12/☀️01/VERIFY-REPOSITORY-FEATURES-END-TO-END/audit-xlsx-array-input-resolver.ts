import { join } from "node:path";
import { mutationInputAudit } from '../../../../../../../🧰️framework/🔨️modules/🛂️manifest/📥️mutation-input-schema/🟦️.ts';

const workspace = process.cwd();
const artifacts = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts";
const roots = [join(artifacts, "📕️xlsx"), join(artifacts, "📰️xml"), "🧰️framework/🔨️modules/🌱️value"];
const documents = new Map<string, unknown>();
const selected = new Set([
  "set-calculation-properties", "replace-array-cells", "update-array-formula",
  "create-array-formula", "restore-shared-formula", "set-array-anchor",
]);
for (const root of roots) {
  for await (const path of new Bun.Glob("**/🔣️.json").scan(join(workspace, root))) {
    const doc = await Bun.file(join(workspace, root, path)).json();
    if (typeof doc.$id === "string") documents.set(doc.$id, doc);
  }
}

for (const name of selected) {
  const id = "https://json.schemas.assets.semio-tech.com/s/stdio/xlsx/ecma-376/base/mutation/" + name + "/schema.json";
  const schema = documents.get(id);
  if (!schema) throw Error("No authored payload schema for " + name);
  const audit = mutationInputAudit(schema, (reference) => documents.get(reference));
  console.log(name, audit.inputs.length, "inputs", audit.findings.map((error) => error.message));
  if (audit.inputs.length === 0 || audit.findings.length > 0) process.exitCode = 1;
}
