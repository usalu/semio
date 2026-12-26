// node check-modelspace.mjs <tree root> <modelspace file or test log with "EXPORT " lines>...
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";
import { createRequire } from "node:module";
const require = createRequire("/Users/ueli/Documents/semio/package.json");
const Ajv = require("ajv");
const [root, ...files] = process.argv.slice(2);
const stdio = join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets");
const cad = join(root, "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any");
const read = (path) => JSON.parse(readFileSync(path, "utf8"));
const validator = new Ajv({ strict: false, allErrors: false });
const added = new Set();
for (const path of [
  ...["🏛️model/🧬️schema/🔣️.json", "🧊️brep/🧬️schema/🔣️.json", "🧊️brep/🧬️schema/📸️snapshot/🔣️.json", "🧊️brep/🧬️schema/💡️inferences/🔣️.json", "🖊️drawing/🧬️schema/🔣️.json", "🖊️drawing/🧬️schema/📸️snapshot/🔣️.json"].map((path) => join(stdio, path)),
  join(root, "🧰️framework/🔨️modules/🧬️schema/🗿️artifact-reference/🪆️child/🧬️schema/🔣️.json"),
  join(root, "🧰️framework/🔨️modules/🧬️schema/🗿️artifact-reference/🔣️.json"),
  join(cad, "🧬️schema/🔣️.json"),
]) {
  const schema = read(path);
  if (!added.has(schema.$id)) validator.addSchema(schema);
  added.add(schema.$id);
}
const validate = validator.compile(read(join(cad, "🚪️io/🗺️spatial/🧬️schema/🔣️.json")));
let failed = 0;
for (const file of files) {
  const text = readFileSync(file, "utf8");
  const documents = text.trimStart().startsWith("{") ? [text] : text.split("\n").filter((line) => line.startsWith("EXPORT ")).map((line) => line.slice(7));
  if (!documents.length) failed++;
  for (const document of documents) {
    const ok = validate(JSON.parse(document));
    if (!ok) failed++;
    console.log(ok ? "valid" : "INVALID", file.split("/").slice(-2).join("/"), ok ? "" : JSON.stringify(validate.errors.slice(0, 3)));
  }
}
process.exit(failed ? 1 : 0);
