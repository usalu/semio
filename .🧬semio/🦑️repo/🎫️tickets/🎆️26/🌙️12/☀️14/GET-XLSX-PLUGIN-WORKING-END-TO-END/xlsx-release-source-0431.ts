import { build } from "esbuild";
import assert from "node:assert/strict";

const roots = ["✏️s/🧑‍💻dev/🎭️variants/📕️stdio-xlsx/🏗️builder/🌐️vite/📦️release.ts","✏️s/🧑‍💻dev/🎭️variants/📕️stdio-xlsx/🏗️builder/🌐️vite/🟦️.ts"];
const activation = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🚀️activation-vite-plugin/🟦️.ts";
for (const [index, entry] of roots.entries()) {
  const built = await build({ absWorkingDir: process.cwd(), entryPoints: [entry], bundle: true, format: "esm", platform: "node", packages: "external", write: false, metafile: true, logLevel: "silent" });
  const inputs = Object.keys(built.metafile!.inputs);
  assert.equal(inputs.includes(activation), index === 1, entry);
  assert(inputs.some(path => path.endsWith("/🧩️common.ts")));
  console.log(`${index === 0 ? "Release" : "Serve"} Vite entry: ${inputs.length} modules, activation ${index === 1 ? "present" : "omitted"}`);
}
