/** 🔮️ The third-party oracle of declared inferences: ajv validates each inferred value (rows on stdin) against its declared JSON schema, and every inference schema leaf in the plugin tree must have a row. */
import Ajv from "ajv";
import { Glob } from "bun";
import { join } from "node:path";

type Row = { id: string; schema: string; value?: unknown; error?: string };

const plugins = join(import.meta.dir, "../../../../🔌️plugins");
const ownService = ["🧊️gltf/", "🧊️generation3d/", "🗺️gismap/", "🀄️wfc/"];
const rows: Row[] = await Bun.stdin.json();
const published = new Map<string, object>();
const leaves: { path: string; id: string }[] = [];
for await (const path of new Glob("**/*.json").scan({ cwd: plugins })) {
  if (path.includes("node_modules") || !path.includes("🧬️schema")) continue;
  const schema = await Bun.file(join(plugins, path)).json().catch(() => undefined);
  if (typeof schema?.$id !== "string") continue;
  published.set(schema.$id, schema);
  if (path.endsWith("🧬️schema/💡️inferences/🔣️.json") && !ownService.some((owner) => path.includes(owner))) leaves.push({ path, id: schema.$id });
}

const failures: string[] = [];
const checked = new Set<string>();
for (const row of rows) {
  try {
    if (row.error !== undefined) throw new Error(row.error);
    const schema = JSON.parse(row.schema);
    const ajv = new Ajv({ strict: false, allErrors: true, validateFormats: false });
    const added = new Set<string>([schema.$id]);
    const addReferences = (source: string) => {
      for (const [, id] of source.matchAll(/"\$ref"\s*:\s*"(https:[^"#]+)/g)) {
        if (added.has(id)) continue;
        const target = published.get(id);
        if (target === undefined) throw new Error(`unpublished reference ${id}`);
        added.add(id);
        ajv.addSchema(target);
        addReferences(JSON.stringify(target));
      }
    };
    addReferences(row.schema);
    const validate = ajv.compile(schema);
    if (!validate(row.value)) throw new Error(ajv.errorsText(validate.errors));
    checked.add(schema.$id);
  } catch (error) {
    failures.push(`${row.id}: ${error instanceof Error ? error.message : String(error)}`);
  }
}
const declared = new Set(rows.map((row) => JSON.parse(row.schema).$id));
failures.push(...leaves.filter((leaf) => !declared.has(leaf.id)).map((leaf) => `${leaf.path}: no declared-inference row`));
console.log(`${checked.size} of ${rows.length} declared inferences valid`);
if (failures.length > 0) {
  console.error(failures.join("\n"));
  process.exit(1);
}
