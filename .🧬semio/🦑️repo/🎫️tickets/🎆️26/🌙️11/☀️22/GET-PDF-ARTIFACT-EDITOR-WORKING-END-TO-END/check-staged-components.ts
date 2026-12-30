/** 🔎️ Prints, without building, whether the published browser modules of the PDF playground match the live sources. */
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
const root = process.cwd();
const sources = await import(root + "/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts");
const activation = await import(root + "/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts");
const modules = activation.builtPluginModulesRootIn(root, "prototype");
for (const name of readdirSync(modules).filter(name => name.includes("stdio"))) {
  const directory = join(modules, name);
  let descriptor: unknown;
  try { descriptor = JSON.parse(readFileSync(join(directory, "🔣️.json"), "utf8")).manifest?.pluginId; } catch { descriptor = "unreadable"; }
  console.log(name, JSON.stringify({ descriptor, marker: existsSync(join(directory, ".semio-artifact.json")), source: sources.readComponentSourceVerdictV1(directory, root) }).slice(0, 600));
}
console.log("modules root", modules);
