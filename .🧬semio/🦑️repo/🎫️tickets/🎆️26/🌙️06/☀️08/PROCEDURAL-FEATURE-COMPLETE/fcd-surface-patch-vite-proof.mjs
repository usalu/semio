import assert from "node:assert/strict";
import { mkdirSync, rmSync } from "node:fs";
import { resolve, join } from "node:path";
import { pathToFileURL } from "node:url";
import { build } from "vite";

const workspace = process.cwd();
const ticket = resolve(workspace, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️06/☀️08/PROCEDURAL-FEATURE-COMPLETE");
const capture = "/Users/ueli/.l/3f08/c/fcd5b40dd5ba";
const relative = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🔁️turn-settle/🟦️.ts";
const target = join(workspace, relative);
const overlay = join(ticket, "🗑️generated/i-proof/p");
const { overlayPatches, patchedSourceVitePlugin } = await import(pathToFileURL(join(workspace, "🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🩹️patches/🟦️.ts")).href);
const { ownedSourceVitePlugins } = await import(pathToFileURL(join(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🧷️owned-source-vite-plugin/🟦️.ts")).href);
const entry = "\\0fcd-proof-entry";
const entryPlugin = { name: "fcd-proof", resolveId: source => source === entry ? entry : null, load: id => id === entry ? `import { SurfaceRenderRefusedError } from ${JSON.stringify(target)}; console.log(SurfaceRenderRefusedError);` : null };
const run = async patched => build({
  configFile: false, root: workspace, logLevel: "silent",
  plugins: [entryPlugin, ...(patched ? [patchedSourceVitePlugin(workspace, overlay)] : []), ...ownedSourceVitePlugins(workspace, capture)],
  build: { write: false, minify: false, rollupOptions: { input: entry, external: id => id !== entry && id !== target, output: { entryFileNames: "proof.js" } } },
});
try {
  mkdirSync(join(ticket, "🗑️generated/i-proof"), { recursive: true });
  assert.deepEqual(overlayPatches({ judged: capture, live: workspace, patches: join(ticket, "fcd-host-patches"), overlay }), [relative]);
  await assert.rejects(run(false), /SurfaceRenderRefusedError.*not exported/s);
  const output = await run(true);
  const chunk = output.output.find(row => row.type === "chunk");
  assert(chunk && chunk.code.includes("class SurfaceRenderRefusedError"));
  assert(chunk.code.includes("this.reason = reason") && chunk.code.includes("this.surfaces = surfaces"));
  console.log("Captured baseline rejects missing export; selected overlay resolves and emits the real error class.");
} finally {
  rmSync(join(ticket, "🗑️generated/i-proof"), { recursive: true, force: true });
}
