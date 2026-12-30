/** 🧪️ Bundles the Raster entry over the prototype stand-in program only to surface bundler errors; the output is never a working app (channel 25, host 28).
 * Run from the workspace root: SEMIO_LANGUAGE=en <bun> <this file>. Output: ticket 🗑️generated/trial-dist. */
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const workspace = process.cwd(), ticket = resolve(import.meta.dirname, "..");
const out = join(ticket, "🗑️generated/trial-dist");
Object.assign(process.env, { SEMIO_PLUGIN: "raster", SEMIO_RENDERER: "react", SEMIO_BUILD_MODE: "prototype", SEMIO_STATIC_SITE: "1", SEMIO_SITE_ENGINES: "surface,editor,graph", S_DATA_DIR: "/semio" });
const load = (path: string) => import(pathToFileURL(join(workspace, path)).href);
const sessions = join(workspace, ".cache/b/p/m/browser/prototype/sessions/raster");
const json = (name: string) => JSON.parse(readFileSync(join(sessions, name), "utf8"));
const owner = "✏️s/🧑‍💻dev/🎭️variants/🖨️raster";
const { createFrameworkOsDevConfig } = await load("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/🏗️builder/🌐️vite/🟦️.ts");
const { specificOsDevBuildInventoryV1 } = await load("✏️s/🧑‍💻dev/🧩️catalog/🏗️builder/🟦️.ts");
const { stdioFormatClaimsVitePluginV1 } = await load("✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🧭️format-claims/🌐️vite/🟦️.ts");
const plugins = json("🔌️plugins.json").filter((row: { pluginId: string }) => row.pluginId === "raster");
const config = createFrameworkOsDevConfig({
  inventory: { ...specificOsDevBuildInventoryV1(), plugins, extensions: [], playgrounds: json("🎠️playgrounds.json"), moduleDirectories: plugins },
  brands: [],
  browserSessionFactories: [],
  referencedAssets: true,
  browserEntry: "/@fs/" + join(workspace, owner, "🚀️entry/🟦️.ts").replaceAll("\\", "/"),
});
const resolved = await config({ command: "build", mode: "prototype" });
const { build } = await import(createRequire(join(workspace, "package.json")).resolve("vite"));
const started = Date.now();
await build({ ...resolved, configFile: false, mode: "prototype", plugins: [stdioFormatClaimsVitePluginV1(workspace), ...resolved.plugins], build: { ...resolved.build, outDir: out, emptyOutDir: true, sourcemap: false, reportCompressedSize: false, minify: false, cssMinify: false } });
console.log(`Trial bundle written in ${Math.round((Date.now() - started) / 1000)} s to ${out}`);
