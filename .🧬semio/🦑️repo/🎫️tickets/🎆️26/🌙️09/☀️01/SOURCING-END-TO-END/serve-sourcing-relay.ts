import { createRequire } from "node:module";
import { join } from "node:path";

/** 🪵️ Hub-linked sourcing dev host for presence between two browser contexts: the same Vite config as `serve-sourcing-native.ts`, but linked to a real `os-hub` (`S_HUB_URL`, no `S_LOCAL_ONLY`) on port 6083, with its own data and cache directories. Never binds 6081.
 * Usage: `S_HUB_URL=http://127.0.0.1:8789 bun serve-sourcing-relay.ts` from the workspace root; serves http://127.0.0.1:6083/.
 * @see ./serve-sourcing-relay.sh */

const root = process.cwd();
const variant = "sourcing";
const hubUrl = process.env.S_HUB_URL ?? "http://127.0.0.1:8789";
if (Number(process.env.S_RELAY_PORT ?? 6083) === 6081) throw new Error("6081 belongs to the local-only host");
const port = Number(process.env.S_RELAY_PORT ?? 6083);
const owner = join(root, "✏️s/🧑‍💻dev/🎭️variants/🪵️sourcing");
Object.assign(process.env, { SEMIO_PLUGIN: variant, SEMIO_RENDERER: "react", SEMIO_BUILD_MODE: "prototype", VITE_SEMIO_PLUGIN: variant, VITE_SEMIO_RENDERER: "react", VITE_SEMIO_APP_ID: "s.sourcing.curation@1/*#editor", SEMIO_VITE_HMR: "0", S_OS_PORT: String(port), S_HUB_URL: hubUrl, VITE_S_HUB_URL: hubUrl, S_DATA_DIR: join(root, ".cache/b/p/m/sourcing-relay-data"), SEMIO_VITE_CACHE_DIRECTORY: join(root, ".cache/b/p/m/sourcing-relay-vite") });
const { createServer } = createRequire(join(root, "package.json"))("vite") as typeof import("vite");
const server = await createServer({ mode: "prototype", configFile: join(owner, "🏗️builder/🌐️vite/🟦️.ts"), configLoader: "native", server: { host: "127.0.0.1", port, strictPort: true, hmr: false } });
await server.listen();
console.log(`Sourcing relay dev host ready on http://127.0.0.1:${port}/`);
