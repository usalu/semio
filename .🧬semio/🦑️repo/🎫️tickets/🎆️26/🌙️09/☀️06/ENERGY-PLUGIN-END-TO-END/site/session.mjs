/** 🎮️ Writes energy's playground session into an interface source with the framework's own builder, from the catalog the source already carries.
 * usage: bun session.mjs <interface source> */
import {chmodSync, copyFileSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync} from "node:fs";
import {join, resolve} from "node:path";

const root = resolve(process.argv[2]), sessions = join(root, ".cache/b/p/m/browser/prototype/sessions"), target = join(sessions, "energy");
const {writePlaygroundSession} = await import(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/🟦️.ts"));
const source = join(sessions, readdirSync(sessions).find(name => name !== "energy") ?? "energy");
const [entries, playgrounds] = ["🔌️plugins.json", "🎠️playgrounds.json"].map(name => JSON.parse(readFileSync(join(source, name), "utf8")));
mkdirSync(target, {recursive: true});
for (const name of ["🔌️plugins.json", "🎠️playgrounds.json"]) if (source !== target) copyFileSync(join(source, name), join(target, name));
const session = writePlaygroundSession("energy", join(target, "🎮️playground-session/🟦️.ts"), {entries, playgrounds});
writeFileSync(join(target, ".semio-artifact.json"), JSON.stringify({version: 1, owner: "playground-session:energy", files: ["🎠️playgrounds.json", "🎮️playground-session/🟦️.ts", "🔌️plugins.json"]}) + "\n");
if (source !== target) rmSync(source, {recursive: true, force: true});
console.log("session", session.plugins.map(plugin => plugin.pluginId).join(), session.defaultAppId);
/** 📇️ The source's generated plugin list carries only its former site's plugins; energy's row takes their place, from the same catalog entry. */
const list = join(root, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🧩️plugins/🟦️.ts"), text = readFileSync(list, "utf8");
if (!text.includes('{ pluginId: "energy",')) {
  const entry = entries.find(row => row.pluginId === "energy"), field = name => `${name}: ${JSON.stringify(entry[name])}`;
  const row = `\t{ ${field("pluginId")}, directoryName: parseInstallationDirectoryV1(${JSON.stringify(entry.directoryName)}), ${["packageId", "packageName", "cratePath", "wasmOut", "role", "capabilities", "contributes", "consumes", "dependsOn", "activationEvents", "extensionPoints", "executionMode"].map(field).join(", ")} },`;
  const lines = text.split("\n"), at = lines.findIndex(line => line.startsWith('\t{ pluginId: "bim",'));
  if (at < 0) throw Error("no row to take the place of");
  lines.splice(at, 1, row);
  chmodSync(list, 0o644);
  writeFileSync(list, lines.join("\n"));
  console.log("plugin list: energy in");
}
