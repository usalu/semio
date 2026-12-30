import { createRequire } from "node:module";
import { join } from "node:path";

/** 🗒️ Graph-free note dev host: the note variant's Vite config on one middleware-free listener, without the repo project graph.
 * Activate first with `🐍️activate-note-native.ts`, then start through the `note-react` entry of `.claude/launch.json`; serves http://127.0.0.1:6080/.
 * @see ../../../🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/serve-pdf-native.ts */

const root = process.cwd();
const port = Number(process.env.S_OS_PORT ?? 6080);
const dataRoot = join(root, ".cache/b/p/m");
const { repositoryCachePartitionRootDataV1 } = await import(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts"));
const products = repositoryCachePartitionRootDataV1(root, "products");
Object.assign(process.env, { SEMIO_PLUGIN: "note", SEMIO_PLUGIN_CATALOG: join(import.meta.dir, "🗑️generated", "catalog"), SEMIO_RENDERER: "react", SEMIO_BUILD_MODE: "prototype", VITE_SEMIO_PLUGIN: "note", VITE_SEMIO_RENDERER: "react", VITE_SEMIO_APP_ID: "s.note.note@1/*#editor", SEMIO_VITE_HMR: "0", S_LOCAL_ONLY: "1", S_OS_PORT: String(port), S_HUB_URL: "", S_DATA_DIR: process.env.S_DATA_DIR ?? join(dataRoot, "note-data"), SEMIO_VITE_CACHE_DIRECTORY: process.env.SEMIO_VITE_CACHE_DIRECTORY ?? join(products, "vite", "note-preview-vite") });
const { createServer } = createRequire(join(root, "package.json"))("vite") as typeof import("vite");
const server = await createServer({ mode: "prototype", configFile: join(root, "✏️s/🧑‍💻dev/🎭️variants/🗒️note/🏗️builder/🌐️vite/🟦️.ts"), configLoader: "native", server: { host: "127.0.0.1", port, strictPort: true, hmr: false } });
await server.listen();
console.log(`Note dev host ready on http://127.0.0.1:${port}/`);
