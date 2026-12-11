import Ajv from "ajv";
import {validateCatalogWorkflowV1} from "./catalog-workflow-admission.ts";
import {readFileSync, statSync} from "node:fs";
import {isAbsolute, join, relative, resolve, sep} from "node:path";

const root = process.cwd();
const ticket = resolve(import.meta.dir);
const read = (path: string) => JSON.parse(readFileSync(path, "utf8"));
const schema = read(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔁️workflow/🗿️artifacts/🔁️workflow/🧬️schema/📸️snapshot/🔣️.json"));
const snapshot = read(join(ticket, "catalog-workflow.json"));
const validate = new Ajv({strict: false}).compile(schema);
if (!validate(snapshot)) throw Error(JSON.stringify(validate.errors));
validateCatalogWorkflowV1(snapshot);
const catalogRoot = process.env.SEMIO_PLUGIN_CATALOG ?? join(root, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated");
const catalog = read(join(catalogRoot, "🦀️catalog.json"));
const mode = process.env.SEMIO_BUILD_MODE ?? "prototype";
if (!["prototype", "release"].includes(mode)) throw Error("SEMIO_BUILD_MODE must be prototype or release");
const required = [
  {plugin: "sourcing", app: "s.sourcing.curation@1/*#editor"},
  {plugin: "puzzle", app: "s.puzzle.puzzle3d@1/*#editor"},
];
let missing = false;
for (const item of required) {
  const rows = catalog.plugins.filter((row: {pluginId: string}) => row.pluginId === item.plugin);
  if (rows.length !== 1 || !snapshot.graph.nodes.some((node: {pluginId: string; appId: string}) => node.pluginId === item.plugin && node.appId === item.app)) throw Error("Catalog or workflow app identity differs: " + item.plugin);
  const row = rows[0], crate = resolve(root, row.cratePath);
  const path = relative(root, crate);
  if (!path || isAbsolute(path) || path === ".." || path.startsWith(".." + sep) || row.wasmOut.includes("/") || row.wasmOut.includes("\\")) throw Error("Component path escapes its declared owner");
  const files = [join(crate, "dist", "components", mode, row.wasmOut), resolve(crate, "../..", "🛂️.descriptor.semio")];
  for (const file of files) {
    let present = false;
    try { present = statSync(file).isFile(); } catch {}
    console.log(JSON.stringify({plugin: item.plugin, file, present}));
    if (!present) missing = true;
  }
}
console.log(JSON.stringify({workflowSchema: "valid", mode, catalogRoot, bundleEncoded: false, componentsQualified: false}));
if (missing) process.exitCode = 1;
