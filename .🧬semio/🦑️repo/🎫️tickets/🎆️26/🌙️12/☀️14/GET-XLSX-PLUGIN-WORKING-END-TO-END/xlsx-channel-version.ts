/** 🤝️ Asks each published module for the app-channel version it was built for. Exit 3 when one differs from the shell's. Usage: `bun xlsx-channel-version.ts root version plugin...` */
import { spawnSync } from "node:child_process";
import { readdirSync } from "node:fs";
import { join } from "node:path";

const [root, expected, ...plugins] = process.argv.slice(2) as [string, string, ...string[]];
const { PLUGIN_DESCRIPTOR_PROBE_SOURCE } = await import(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🛂️descriptor/🟦️.ts"));
const start = PLUGIN_DESCRIPTOR_PROBE_SOURCE.indexOf("const bytes = await component.describe.describe();");
if (start < 0) throw Error("the descriptor probe changed");
const source = `${PLUGIN_DESCRIPTOR_PROBE_SOURCE.slice(0, start)}process.stdout.write(String(await component.reactor.channelVersion()));\n`;
const modules = join(root, ".cache/b/p/m/browser/prototype/modules");
const directories = readdirSync(modules);
for (const plugin of plugins) {
  const directory = directories.find((name) => name.replace(/^[^a-z]+/u, "") === plugin)!;
  const module = readdirSync(join(modules, directory)).find((name) => name.endsWith("_component.js"))!;
  const answered = spawnSync("node", ["--experimental-wasm-jspi", "--input-type=module", "--eval", source, join(modules, directory, module)], { cwd: root, encoding: "utf8" });
  if (answered.status !== 0) throw Error(`${plugin}: ${answered.stderr.slice(-2000)}`);
  console.log(`[probe] ${plugin} states channel version ${answered.stdout.trim()}, shell ${expected}`);
  if (answered.stdout.trim() !== expected) process.exitCode = 3;
}
