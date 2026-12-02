import { installedProceduralVite } from "./installed-procedural-vite.ts";
import { createRequire } from "node:module";
import { join } from "node:path";

/** 🧭️ Native generation3d React dev host: the managed Vite service shape (middleware-mode server on one shared listener) without the repo graph.
 * Usage: `bun serve-generation3d-native.ts` from the workspace root; serves http://127.0.0.1:6018/?plugin=generation3d.
 * Needs the staged `procedural` component and its activation receipt (see 📓️react-native-serve-2026-11-23.md).
 * @see ../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧬️schema/🔣️.json */

const root = process.cwd();
const variant = "generation3d";
const port = Number(process.env.S_OS_PORT ?? 6018);
const owner = join(root, "✏️s/🧑‍💻dev/🎭️variants/🌀️procedural");
const data = process.env.S_DATA_DIR ?? join(root, ".cache/b/p/m/generation3d-data");
const viteCache = process.env.SEMIO_VITE_CACHE_DIRECTORY ?? join(root, ".cache/b/p/m/generation3d-preview-vite");
Object.assign(process.env, { SEMIO_PLUGIN: variant, SEMIO_RENDERER: "react", SEMIO_BUILD_MODE: "prototype", VITE_SEMIO_PLUGIN: variant, VITE_SEMIO_RENDERER: "react", VITE_SEMIO_APP_ID: "s.procedural.generation3d@1/*#editor", SEMIO_VITE_HMR: "0", S_LOCAL_ONLY: "1", S_OS_PORT: String(port), S_HUB_URL: "", S_DATA_DIR: data, SEMIO_VITE_CACHE_DIRECTORY: viteCache });
const { createServer } = createRequire(join(root, "package.json"))("vite") as typeof import("vite");
const { default: configuration } = await import(join(owner, "🏗️builder/🌐️vite/🟦️.ts"));
const config = await configuration({ command: "serve", mode: "prototype" });
const components = installedProceduralVite("react", root, process.env.SEMIO_PROBE_RUNTIME_DIR,
  process.env.SEMIO_PROBE_BREP_MODULE_DIR, process.env.SEMIO_PROBE_MATH_MODULE_DIR,
  process.env.SEMIO_PROBE_FLOW_MODULE_DIR, process.env.SEMIO_PROBE_PREFERRED_BREP_MODULE_DIR);
const server = await createServer({ ...config, plugins: [components, ...(config.plugins ?? [])], mode: "prototype", configFile: false, server: { ...config.server, host: "127.0.0.1", port, strictPort: true, hmr: false, watch: null } });
await server.listen();
console.log(`generation3d React dev host ready on http://127.0.0.1:${port}/?plugin=generation3d`);
