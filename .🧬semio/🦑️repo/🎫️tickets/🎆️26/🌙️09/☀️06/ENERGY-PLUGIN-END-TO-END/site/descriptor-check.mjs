/** 🛂️ Loads a materialized component's descriptor with the interface's own admission, as the shell does at start, and reports the refusal. Field-list comparison alone misses readers that only one side has.
 * usage: bun descriptor-check.mjs <interface src> <materialized plugin folder> ; exit 1 on refusal. */
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
const [source, folder] = process.argv.slice(2);
globalThis.fetch = async (url) => new Response(readFileSync(join(folder, decodeURIComponent(new URL(url).pathname).split("/").pop())));
const { fetchDescriptorManifest } = await import(pathToFileURL(resolve(source, "🧰️framework/🔨️modules/🎠️kernel/🛂️descriptor-admission/🟦️.ts")).href);
try {
  const manifest = await fetchDescriptorManifest("energy", "http://component.invalid/bridge.js");
  console.log(`[descriptor] accepted: ${manifest.apps?.length ?? 0} apps, interface ${source}`);
} catch (error) {
  console.log(`[descriptor] REFUSED by ${source}: ${String(error.message ?? error).slice(0, 300)}`);
  process.exit(1);
}
