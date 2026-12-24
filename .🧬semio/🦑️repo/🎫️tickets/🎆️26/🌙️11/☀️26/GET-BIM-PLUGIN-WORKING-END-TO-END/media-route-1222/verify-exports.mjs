/** 🔭️ Serves the two provider modules through Vite with the hook on and lists their exports. usage: bun verify-exports.mjs <scratch directory> */
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { missingExports } from "./missing-exports.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const root = here.slice(0, here.indexOf("/.🧬semio/"));
const require = createRequire(join(root, "package.json"));
const { createServer } = await import(pathToFileURL(join(dirname(require.resolve("vite/package.json")), "dist/node/index.js")).href);
const react = (await import(pathToFileURL(join(dirname(require.resolve("@vitejs/plugin-react/package.json")), "dist/index.js")).href)).default;
process.env.SEMIO_VITE_STAND_IN = join(here, "stand-in-plugin.mjs");
const elements = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine");
const server = await createServer({ configFile: false, root, logLevel: "warn", cacheDir: join(process.argv[2], "cache"), appType: "custom", plugins: [react()], server: { middlewareMode: true, hmr: false, ws: false, watch: null }, optimizeDeps: { noDiscovery: true, include: [] } });
for (const { file, name } of missingExports) {
  const served = await server.environments.client.transformRequest("/@fs" + elements + file);
  console.log(name, new RegExp(`function ${name}\\b`).test(served.code) ? "exported by the served module" : "NOT served");
}
await server.close();
