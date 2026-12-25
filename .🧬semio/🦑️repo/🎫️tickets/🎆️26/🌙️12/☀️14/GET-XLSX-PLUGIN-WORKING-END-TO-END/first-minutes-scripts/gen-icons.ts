import { writeFileSync, readFileSync, existsSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
const root = process.argv[2]!, write = process.argv[3] === "write";
const assets = join(root, "🧰️framework/🔨️modules/🖼️assets");
const { renderCatalogArtifacts } = await import(join(assets, "🔣️icons/🏗️builder/📽️projection/🟦️.ts"));
for (const { path, content } of renderCatalogArtifacts("all")) {
  if (existsSync(path) && readFileSync(path, "utf8") === content) continue;
  console.log(path.slice(root.length + 1));
  if (write) { mkdirSync(dirname(path), { recursive: true }); writeFileSync(path, content); }
}
