// 🔎️ Read-only inventory of derivation references for registered version fixtures.
import { readdir, readFile } from "node:fs/promises";
import { join, relative } from "node:path";
const roots = ["🌎️hub", "🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory", "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host", "🧰️framework/🛍️products/💻️os/🧪️tests/🧫️fixtures/📇️directory"];
const pattern = /generation-stage|two-package|stdio-gis-bootstrap|compiled-dependencies|gis-map-frozen-binding-v1|browser-document-open-v1|document-open-plan-v1|document-execution-target-lease-v1|trustedBootstrapProfileEncoding|descriptorHex/;
async function visit(directory) {
  for (const entry of await readdir(directory, { withFileTypes: true })) {
    if (["node_modules", "target", "dist"].includes(entry.name)) continue;
    const file = join(directory, entry.name);
    if (entry.isDirectory()) await visit(file);
    else if (/\.(?:ts|rs|md|json)$/.test(entry.name) && !file.endsWith("🔣️.json")) {
      const lines = (await readFile(file, "utf8")).split("\n");
      for (let i = 0; i < lines.length; i++) if (pattern.test(lines[i])) console.log(`${relative(process.cwd(), file)}:${i + 1} ${lines[i].trim().slice(0, 240)}`);
    }
  }
}
for (const root of roots) await visit(root);
