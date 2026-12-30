/** 🌉️ Renders the two host files of a built module with the clone's own generators, so they speak the app channel of the bundled host: `bun bridge.ts <moduleDir>`. */
import { readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
const bundle = `${resolve(import.meta.dirname, "..")}/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization`;
const { monolithicComponentTable, pluginComponentBridgeSource } = await import(`${bundle}/🌉️component-bridge-source/🟦️.ts`);
const { hostShimSource } = await import(`${resolve(import.meta.dirname, "..")}/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪢️host-shim-source/🟦️.ts`);
const [directory] = process.argv.slice(2);
const base = readdirSync(directory!).find((name) => name.endsWith("_component.js"))!.slice(0, -3);
const descriptor = JSON.parse(readFileSync(join(directory!, "🔣️.json"), "utf8"));
const bridge = pluginComponentBridgeSource(base, monolithicComponentTable(descriptor, base));
const files = { "🌉️bridge.js": bridge, "🟨️.js": hostShimSource() };
const compare = process.env.POC_COMPARE;
for (const [name, text] of Object.entries(files)) {
  if (compare) console.log(name, "same as the working module:", text === readFileSync(join(compare, name), "utf8"));
  else writeFileSync(join(directory!, name), text);
}
if (!compare) console.log("host files rendered from the clone for", base);
