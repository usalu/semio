import { createRequire } from "node:module";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { specificOsDevBuildInventoryV1 } from "../../../../../../../✏️s/🧑‍💻dev/🧩️catalog/📦️packages/🟦️typescript/🏗️builder/🟦️.ts";
import { MODULE_PLUGIN_ROUTE, moduleDirectoryName, moduleRoutePath } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🟦️.ts";

/** 🪵️ Hub-linked sourcing dev host for presence between two browser contexts: the same Vite config as `serve-sourcing-native.ts`, but linked to a real `os-hub` (`S_HUB_URL`, no `S_LOCAL_ONLY`) on port 6083, with its own data and cache directories. Never binds 6081.
 * Usage: `S_HUB_URL=http://127.0.0.1:8789 bun serve-sourcing-relay.ts` from the workspace root; serves http://127.0.0.1:6083/.
 * @see ./serve-sourcing-relay.sh */

const root = process.cwd();
const variant = "sourcing";
const hubUrl = process.env.S_HUB_URL ?? "http://127.0.0.1:8789";
if (Number(process.env.S_RELAY_PORT ?? 6083) === 6081) throw new Error("6081 belongs to the local-only host");
const port = Number(process.env.S_RELAY_PORT ?? 6083);
const owner = join(root, "✏️s/🧑‍💻dev/🎭️variants/🪵️sourcing");
delete process.env.S_LOCAL_ONLY;
delete process.env.S_LOCAL_RELAY_URL;
delete process.env.S_LOCAL_RELAY_SECRET;
Object.assign(process.env, { SEMIO_PLUGIN: variant, SEMIO_RENDERER: "react", SEMIO_BUILD_MODE: "prototype", VITE_SEMIO_PLUGIN: variant, VITE_SEMIO_RENDERER: "react", VITE_SEMIO_APP_ID: "s.sourcing.curation@1/*#editor", SEMIO_VITE_HMR: "0", S_OS_PORT: String(port), S_HUB_URL: hubUrl, VITE_S_HUB_URL: hubUrl, S_DATA_DIR: process.env.S_PRESENCE_DATA_DIR ?? join(root, ".cache/b/p/m/sourcing-relay-data"), SEMIO_VITE_CACHE_DIRECTORY: process.env.S_PRESENCE_VITE_CACHE_DIR ?? join(root, ".cache/b/p/m/sourcing-relay-vite") });
const { createServer, mergeConfig } = createRequire(join(root, "package.json"))("vite") as typeof import("vite");
const localSourcing = `${MODULE_PLUGIN_ROUTE}/${moduleDirectoryName(variant, specificOsDevBuildInventoryV1().plugins)}`;
const requireHubSourcing: import("vite").Plugin = {
  name: "presence-require-hub-sourcing",
  enforce: "pre",
  configureServer(server) {
    server.middlewares.use((request, response, next) => {
      const path = moduleRoutePath(request.url ?? "");
      if (path === localSourcing || path?.startsWith(`${localSourcing}/`)) {
        response.statusCode = 404;
        response.end();
        return;
      }
      next();
    });
  },
};
const { default: config } = await import(pathToFileURL(join(owner, "🏗️builder/🌐️vite/🟦️.ts")).href);
const viteConfig = mergeConfig({ plugins: [requireHubSourcing] }, await config({ command: "serve", mode: "prototype" }));
const server = await createServer(mergeConfig(viteConfig, { mode: "prototype", configFile: false, server: { host: "127.0.0.1", port, strictPort: true, hmr: false, watch: null } }));
await server.listen();
console.log(`Sourcing relay dev host ready on http://127.0.0.1:${port}/`);
