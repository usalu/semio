import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
const root = process.argv[2]!, out = process.argv[3]!;
const { renderCatalogArtifacts } = await import(join(root, "🧰️framework/🔨️modules/🖼️assets/🔣️icons/🏗️builder/📽️projection/🟦️.ts"));
let n = 0;
for (const { path, content } of renderCatalogArtifacts("all")) if (/generated\/(🖼️icons|🪪️icon-name|🔤️shortcodes)\/|README/.test(path)) { writeFileSync(`${out}/${n}`, content); console.log(n++, path); }
