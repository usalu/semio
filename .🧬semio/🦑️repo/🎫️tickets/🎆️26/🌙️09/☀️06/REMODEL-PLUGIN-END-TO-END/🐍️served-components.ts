/** 🔏️ Compares every core module a playground serves with the published one, so a stale activation is found before the acceptance. Usage: bun <this file> <origin> <copy> <directory,…> */
import { createHash } from "node:crypto";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const [origin, copy, directories] = process.argv.slice(2) as [string, string, string];
const { MODULE_PLUGIN_ROUTE } = await import(join(copy, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/📋️data/🟦️.ts"));
const root = join(process.env.SEMIO_MACHINE_STATE_DIRECTORY!, "b/p/m/browser/release/modules");
const sha = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
let stale = 0;
for (const directory of directories.split(",")) {
  const cores = readdirSync(join(root, directory)).filter(name => name.endsWith(".core.wasm"));
  if (cores.length === 0) { stale++; console.log(`${directory}: no published core`); }
  for (const name of cores) {
    const published = sha(readFileSync(join(root, directory, name)));
    const response = await fetch(`${origin}${MODULE_PLUGIN_ROUTE}/${encodeURIComponent(directory)}/${name}`);
    const served = sha(new Uint8Array(await response.arrayBuffer()));
    if (served !== published || !response.ok) stale++;
    console.log(`${directory}/${name}: ${served === published ? "current" : "STALE"} served ${served.slice(0, 16)} published ${published.slice(0, 16)}`);
  }
}
process.exit(stale === 0 ? 0 : 1);
