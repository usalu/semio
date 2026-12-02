import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
const root = process.cwd();
const discovery = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🔎️discovery/🟦️.ts";
const cratePath = "🌎️hub/🧩️compositions/🌍️gis/🧩️component/📦️packages/🦀️rust";
const { parsePlaygroundsForCrate } = await import(resolve(root, discovery));
const descriptor = JSON.parse(readFileSync(resolve(root, "🌎️hub/🧩️compositions/🌍️gis/🧩️component/🔣️.json"), "utf8"));
const published = JSON.parse(readFileSync(resolve(root, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🚀️playgrounds.json"), "utf8"));
const rows = parsePlaygroundsForCrate(resolve(root, cratePath, "Cargo.toml"), "gis", cratePath, root);
for (const row of rows) {
  assert.ok(descriptor.manifest.apps.some((app: { id: string }) => app.id === row.app));
  assert.ok(descriptor.manifest.apps.some((app: { id: string }) => app.id === row.app.replace(/#editor$/, "#viewer")));
  assert.equal(row.viewerPath, `/?plugin=${row.variant}&role=viewer`);
  assert.equal(published.find((item: { variant: string }) => item.variant === row.variant)?.viewerPath, row.viewerPath);
}
console.log(`Validated ${rows.length} GIS variants against editor/viewer identities and published routes`);
