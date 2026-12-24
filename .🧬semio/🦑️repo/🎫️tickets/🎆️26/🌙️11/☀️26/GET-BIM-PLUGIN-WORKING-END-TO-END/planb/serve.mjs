/** 🛟️ Local test route: serves the BIM editor from a private copy of a source snapshot with an already materialized
 * component, without the playground start's orchestration. usage: bun serve.mjs <copy of the snapshot> [port] [development|production]
 * The last argument picks React's build and the matching JSX; each build has its own dependency cache, and each port other than 6320 its own kept documents. */
import { existsSync, mkdirSync, readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { pathToFileURL } from "node:url";
import { snapshotPin } from "../media-route-1222/pin-snapshot.mjs";

const [root, port = "6320", react = "development"] = process.argv.slice(2);
if (react !== "development" && react !== "production") throw new Error(`React build ${react} is neither development nor production`);
Object.assign(process.env, { SEMIO_PLUGIN: "bim", SEMIO_RENDERER: "react", SEMIO_VITE_HMR: "0", SEMIO_BUILD_MODE: "prototype", S_OS_PORT: port, NODE_ENV: react, SEMIO_VITE_CACHE_DIRECTORY: join(root, react === "production" ? ".cache/b/p/m/vite-production" : ".cache/b/p/m/vite"), S_DATA_DIR: join(dirname(root), port === "6320" ? "data" : `data-${port}`) });
/** 📌️ The dependency links of the copy lead into the live tree, also for what Bun itself loads to read the Vite config; those files are read from the copy, so a half arrived change in the live tree cannot stop the start. */
const live = decodeURIComponent(new URL("../", import.meta.url).pathname).split("/.🧬semio/")[0];
Bun.plugin({ name: "snapshot-pin-native", setup(build) {
  build.onLoad({ filter: /\.tsx?$/ }, ({ path }) => {
    const inside = path.startsWith(`${live}/`) ? path.slice(live.length + 1) : "";
    const kept = inside && !/^\.|^node_modules\//u.test(inside) ? join(root, inside) : path;
    return { contents: readFileSync(existsSync(kept) ? kept : path, "utf8"), loader: path.endsWith("x") ? "tsx" : "ts" };
  });
} });
mkdirSync(process.env.S_DATA_DIR, { recursive: true });
const require = createRequire(join(root, "package.json"));
const { createServer } = await import(pathToFileURL(join(dirname(require.resolve("vite/package.json")), "dist/node/index.js")).href);
const config = await (await import(pathToFileURL(join(root, "✏️s/🧑‍💻dev/🎭️variants/🏙️bim/🏗️builder/🌐️vite/🟦️.ts")).href)).default({ command: "serve", mode: "prototype" });
/** 🧭️ Only React and the JSX runtime are the production ones. The shell still has to know that Vite serves its modules one by one: with `PROD` its workers look for the document store beside a bundle that does not exist here, and nothing is saved. */
const define = { ...config.define, "import.meta.env.PROD": "false", "import.meta.env.DEV": "true" };
const server = await createServer({ ...config, configFile: false, mode: "prototype", define, plugins: [snapshotPin(root), ...config.plugins], server: { ...config.server, host: "127.0.0.1", port: Number(port), strictPort: true, hmr: false, watch: null } });
await server.listen();
console.log(`[planb] listening on http://127.0.0.1:${port}/ from ${root}, React ${react}`);
