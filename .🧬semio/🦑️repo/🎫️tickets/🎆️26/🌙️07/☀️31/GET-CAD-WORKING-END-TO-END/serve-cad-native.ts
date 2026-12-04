import { createReadStream, statSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";

/** 🛰️ Native cad dev host: the variant's Vite config on one listener, without the repo graph.
 * Usage: `bun serve-cad-native.ts` from the workspace root; serves http://127.0.0.1:6020/.
 * @see ./native-stage-modules.ts */

const root = process.cwd();
const variant = "cad";
const port = Number(process.env.S_OS_PORT ?? 6020);
const owner = join(root, "✏️s/🧑‍💻dev/🎭️variants/📐️cad");
Object.assign(process.env, { SEMIO_PLUGIN: variant, SEMIO_RENDERER: "react", SEMIO_BUILD_MODE: "prototype", VITE_SEMIO_PLUGIN: variant, VITE_SEMIO_RENDERER: "react", VITE_SEMIO_APP_ID: "s.cad.cad@1/*#editor", SEMIO_VITE_HMR: "0", S_LOCAL_ONLY: "1", S_OS_PORT: String(port), S_HUB_URL: "", S_DATA_DIR: process.env.S_DATA_DIR ?? join(root, ".cache/b/p/m/cad-data"), SEMIO_VITE_CACHE_DIRECTORY: process.env.SEMIO_VITE_CACHE_DIRECTORY ?? join(root, ".cache/b/p/m/cad-preview-vite") });
const require = createRequire(join(root, "package.json"));
const { createServer } = require("vite") as typeof import("vite");
const { stop } = createRequire(require.resolve("vite/package.json"))("esbuild") as typeof import("esbuild");
process.prependOnceListener("SIGTERM", stop);
const diagnosticCore = process.env.CAD_HYDRATION_TRACE_CORE;
const server = await createServer({ mode: "prototype", configFile: join(owner, "🏗️builder/🌐️vite/🟦️.ts"), configLoader: "native", server: { host: "127.0.0.1", port, strictPort: true, hmr: false, ...(diagnosticCore || process.env.CAD_ACCEPTANCE_FROZEN === "1" ? { watch: null } : {}) } });
if (diagnosticCore) {
  const listener = server.httpServer;
  if (!listener) throw new Error("Private diagnostics server has no HTTP listener");
  const requestHandlers = listener.listeners("request");
  const bytes = statSync(diagnosticCore).size;
  listener.removeAllListeners("request");
  listener.on("request", (request, response) => {
    if (!request.url?.split("?", 1)[0]?.endsWith("/semio_hub_cad_component.core.wasm")) {
      for (const handle of requestHandlers) handle.call(listener, request, response);
      return;
    }
    response.writeHead(200, { "Content-Type": "application/wasm", "Content-Length": bytes, "Cache-Control": "no-store" });
    if (request.method === "HEAD") { response.end(); return; }
    createReadStream(diagnosticCore).on("error", error => response.destroy(error)).pipe(response);
  });
}
await server.listen();
console.log(`Cad dev host ready on http://127.0.0.1:${port}/`);
