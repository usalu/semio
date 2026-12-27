/** 🚢️ The production bundle of the energy editor from a private copy of one sealed source snapshot with its staged component (after BIM's site/build.mjs).
 * usage: bun bundle.mjs <copy of the snapshot> <output folder> [--overlays <json file> | live shell source path …]; export the result with play/🔨️modules/🌐️static-site. */
import { existsSync, mkdirSync, readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, relative, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { snapshotPin } from "../../../../🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/media-route-1222/pin-snapshot.mjs";

const [snapshot, destination, ...shellInputs] = process.argv.slice(2);
if (!snapshot || !destination || (shellInputs[0] === "--overlays" && shellInputs.length !== 2)) throw new Error("usage: bun bundle.mjs <copy of the snapshot> <output folder> [--overlays <json file> | live shell source path …]");
const shellFiles = shellInputs[0] === "--overlays" ? JSON.parse(readFileSync(shellInputs[1], "utf8")) : shellInputs;
if (!Array.isArray(shellFiles) || !shellFiles.every(file => typeof file === "string" && file.length > 0) || new Set(shellFiles).size !== shellFiles.length) throw Error("Shell overlays must be a list of unique source paths");
const root = resolve(snapshot), out = resolve(destination);
const port = "6106", react = "production";
Object.assign(process.env, { SEMIO_PLUGIN: "energy", VITE_SEMIO_DEFAULT_EXAMPLE: "demo", SEMIO_RENDERER: "react", SEMIO_VITE_HMR: "0", SEMIO_BUILD_MODE: "prototype", S_OS_PORT: port, NODE_ENV: react, SEMIO_VITE_CACHE_DIRECTORY: join(root, react === "production" ? ".cache/b/p/m/vite-production" : ".cache/b/p/m/vite"), S_DATA_DIR: join(dirname(root), "data") });
/** 📌️ The dependency links of the copy lead into the live tree, also for what Bun itself loads to read the Vite config; those files are read from the copy, so a half arrived change in the live tree cannot stop the start. */
const live = decodeURIComponent(new URL("../", import.meta.url).pathname).split("/.🧬semio/")[0];
const shellSources = new Map(shellFiles.map(file => [join(root, file), readFileSync(join(live, file), "utf8")]));
const appliedShellSources = new Set();
const shellOverlay = { name: "semio-local:shell-overlay", enforce: "pre", resolveId(source, importer) {
  if (!importer || !source.startsWith("./")) return null;
  const file = resolve(dirname(importer), source);
  return shellSources.has(file) ? file : null;
}, load(id) {
  if (!shellSources.has(id)) return null;
  appliedShellSources.add(id);
  return shellSources.get(id);
} };
Bun.plugin({ name: "snapshot-pin-native", setup(build) {
  build.onLoad({ filter: /\.tsx?$/ }, ({ path }) => {
    const inside = path.startsWith(`${live}/`) ? path.slice(live.length + 1) : "";
    const kept = inside && !/^\.|^node_modules\//u.test(inside) ? join(root, inside) : path;
    return { contents: readFileSync(existsSync(kept) ? kept : path, "utf8"), loader: path.endsWith("x") ? "tsx" : "ts" };
  });
} });
mkdirSync(process.env.S_DATA_DIR, { recursive: true });
const require = createRequire(join(root, "package.json"));
const { build } = await import(pathToFileURL(join(dirname(require.resolve("vite/package.json")), "dist/node/index.js")).href);
const config = await (await import(pathToFileURL(join(root, "✏️s/🧑‍💻dev/🎭️variants/🔋️energy/🏗️builder/🌐️vite/🟦️.ts")).href)).default({ command: "build", mode: "prototype" });
/** 🏷️ The owned layout names every file of the repository; files of linked dependencies lie outside the copy and get a hashed name in the same folder. */
const folder = config.build.assetsDir, owned = (name, other) => (info) => { try { return name(info); } catch { return `${folder}/${other}`; } };
const named = (output) => ({ ...output, entryFileNames: owned(output.entryFileNames, "[name]-[hash].js"), chunkFileNames: owned(output.chunkFileNames, "[name]-[hash].js"), assetFileNames: owned(output.assetFileNames, "[name]-[hash][extname]") });
const output = named(config.build.rollupOptions.output);
/** 🕳️ Engines of other plugins that were never built for this copy: a stand-in that refuses with a clear message, listed at the end. */
const absent = new Set(), absentEngines = { name: "semio-local:absent-engines", enforce: "pre", load(id) {
  const file = id.split("?")[0];
  if (!file.startsWith(join(root, ".cache/b/p/m/browser")) || existsSync(file) || !/\.(?:js|wasm)$/u.test(file)) return null;
  absent.add(file.slice(root.length + 1));
  return `const refuse = () => { throw new Error(${JSON.stringify(`This site does not contain the engine ${file.split("/").pop()}`)}); };\nexport default refuse;\n`;
} };
await build({ ...config, configFile: false, mode: "prototype", plugins: [shellOverlay, absentEngines, snapshotPin(root), ...config.plugins], worker: { ...config.worker, rollupOptions: { output }, plugins: () => [shellOverlay, absentEngines, snapshotPin(root), ...config.worker.plugins()] }, build: { ...config.build, rollupOptions: { ...config.build.rollupOptions, output }, outDir: out, emptyOutDir: true, sourcemap: false, minify: "esbuild", reportCompressedSize: false } });
const unused = [...shellSources.keys()].filter(file => !appliedShellSources.has(file));
if (unused.length) throw Error(`Requested shell overlays were not used: ${unused.map(file => relative(root, file)).join(", ")}`);
for (const file of appliedShellSources) console.log(`[site] applied shell overlay ${relative(root, file)}`);
for (const name of absent) console.log(`[site] stand-in for ${name}`);
console.log(`[site] built ${out}`);
