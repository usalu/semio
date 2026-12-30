/** 🌉️ Compares (or with `--write` replaces) the two host files of a built module with those the generators of a capture render: `bun bridge-from-capture.ts <capture> <moduleDir> [--write]`. */
import { readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
const [capture, directory, write] = process.argv.slice(2);
const bundle = `${capture}/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization`;
const { monolithicComponentTable, pluginComponentBridgeSource } = await import(`${bundle}/🌉️component-bridge-source/🟦️.ts`);
const { hostShimSource } = await import(`${bundle}/🪢️host-shim-source/🟦️.ts`);
const base = readdirSync(directory!).find((name) => name.endsWith("_component.js"))!.slice(0, -3);
const descriptor = JSON.parse(readFileSync(join(directory!, "🔣️.json"), "utf8"));
for (const [name, text] of [["🌉️bridge.js", pluginComponentBridgeSource(base, monolithicComponentTable(descriptor, base))], ["🟨️.js", hostShimSource()]] as const) {
  console.log(name, "same as the capture's rendering:", text === readFileSync(join(directory!, name), "utf8"));
  if (write === "--write") writeFileSync(join(directory!, name), text);
}
