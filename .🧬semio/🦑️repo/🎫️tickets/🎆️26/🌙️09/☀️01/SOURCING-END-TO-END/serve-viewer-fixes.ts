import { createRequire } from "node:module";
import { join } from "node:path";

/** 🪵️ Native sourcing dev host: the variant's Vite config on one listener, without the repo graph.
 * Private viewer-fixes copy of serve-sourcing-native.ts: port 6091 and its own data and vite cache directories, so 6081 is untouched.
 * @see ./🚀️launch-path-2026-11.md */

const root = process.cwd();
const variant = "sourcing";
const port = Number(process.env.S_OS_PORT ?? 6091);
const owner = join(root, "✏️s/🧑‍💻dev/🎭️variants/🪵️sourcing");
Object.assign(process.env, { SEMIO_PLUGIN: variant, SEMIO_RENDERER: "react", SEMIO_BUILD_MODE: "prototype", VITE_SEMIO_PLUGIN: variant, VITE_SEMIO_RENDERER: "react", VITE_SEMIO_APP_ID: "s.sourcing.curation@1/*#editor", SEMIO_VITE_HMR: "0", S_LOCAL_ONLY: "1", S_OS_PORT: String(port), S_HUB_URL: "", S_DATA_DIR: join(root, ".cache/b/p/m/sourcing-data-vf"), SEMIO_VITE_CACHE_DIRECTORY: join(root, ".cache/b/p/m/sourcing-preview-vite-vf") });
const { createServer } = createRequire(join(root, "package.json"))("vite") as typeof import("vite");
const server = await createServer({ mode: "prototype", configFile: join(owner, "🏗️builder/🌐️vite/🟦️.ts"), configLoader: "native", server: { host: "127.0.0.1", port, strictPort: true, hmr: false } });
await server.listen();
console.log(`Sourcing curation dev host ready on http://127.0.0.1:${port}/`);
