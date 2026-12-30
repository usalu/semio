import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

/** 📚️ Refreshes the shared generated plugin catalog from the committed descriptors without the project graph: every plugin whose descriptor speaks the
 * current channel is listed, no plugin that is listed now may drop out, and only changed files are written. `--plan` writes nothing.
 * Usage from the workspace root: `repo tools exec --light bun -- <this file> [--plan]`. */
const root = process.cwd(), generated = join(root, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated"), registry = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry");
const { renderCatalogFiles } = await import(join(registry, "📽️projection/🟦️.ts"));
const { parseCatalogPublicationV1 } = await import(join(registry, "📣️publication/🟦️.ts"));
const publication = parseCatalogPublicationV1(JSON.parse(readFileSync(join(generated, "📣️publication.json"), "utf8")));
const ids = (text: string): string[] => (JSON.parse(text) as { pluginId: string }[]).map((row) => row.pluginId);
const { files } = renderCatalogFiles(root, undefined, "exclude", publication) as { files: Record<string, string> };
const before = ids(readFileSync(join(generated, "🔌️plugins.json"), "utf8")), after = ids(files["🔌️plugins.json"]!);
console.log(`plugins before: ${before.join(", ")}; after: ${after.join(", ")}`);
const lost = before.filter((id) => !after.includes(id));
if (lost.length) throw new Error(`the refresh would drop ${lost.join(", ")}`);
for (const [name, text] of Object.entries(files)) {
  const path = join(generated, name);
  if (existsSync(path) && readFileSync(path, "utf8") === text) continue;
  console.log(`changed ${name}`);
  if (process.argv.includes("--plan")) continue;
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, text);
}
