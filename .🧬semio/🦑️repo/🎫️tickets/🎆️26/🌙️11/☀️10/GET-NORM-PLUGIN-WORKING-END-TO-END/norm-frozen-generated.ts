/** 🧊️ Renders the ignored style and icon projections of the frozen tree from its own sources, never from the live tree. */
import { mkdirSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
const root = join(homedir(), "norm-frozen"), modules = join(root, "🧰️framework", "🔨️modules");
const styling = await import(join(modules, "🖱️ui", "🎨️styling", "📽️projection", "🟦️.ts"));
const icons = await import(join(modules, "🖼️assets", "🔣️icons", "🏗️builder", "📽️projection", "🟦️.ts"));
let written = 0;
for (const { path, content } of [...styling.renderStylingArtifacts(), ...icons.renderCatalogArtifacts("all").filter((row: { path: string }) => row.path.includes("🤖️generated"))]) {
  if (!String(path).startsWith(`${root}/`)) throw new Error(`outside the frozen tree: ${path}`);
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, content);
  written++;
}
console.log("generated", written);
