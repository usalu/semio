/** 🧰️ Runs the validated Raster Vite graph under a bounded Node heap. Invoke through vite-direct.ts --node. */
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const tree = resolve(process.argv[2]);
process.chdir(tree);
Object.assign(process.env, JSON.parse(process.argv[3]));
const configPath = join(tree, "✏️s/🧑‍💻dev/🎭️variants/🖨️raster/🏗️builder/🌐️vite/🟦️.ts");
const fromConfig = createRequire(configPath);
globalThis.require = fromConfig;
const vitePackage = pathToFileURL(fromConfig.resolve("vite/package.json"));
const { build, loadConfigFromFile } = await import(new URL("./dist/node/index.js", vitePackage).href);
const release = { command: "build", mode: "release" };
const phaseTrace = process.env.RASTER_VITE_TRACE === "1" ? (await import("./vite-phase-trace.mjs")).createVitePhaseTrace() : undefined;
phaseTrace?.mark("config-start");
const loaded = await loadConfigFromFile(release, configPath, tree, "warn", undefined, "bundle");
phaseTrace?.mark("config-end");
if (!loaded) throw Error("Raster Vite did not provide its release configuration");
const config = loaded.config;
const report = (stage) => {
  const { heapUsed, external, arrayBuffers } = process.memoryUsage();
  const mib = (bytes) => Math.round(bytes / (1024 * 1024));
  console.log(`${stage}; Node peak resident ${Math.round(process.resourceUsage().maxRSS / 1024)} MiB, heap ${mib(heapUsed)} MiB, external ${mib(external)} MiB, arrays ${mib(arrayBuffers)} MiB`);
};
let modules = 0;
const progress = {
  name: "raster-node-vite-progress",
  moduleParsed() {
    if (++modules % 500 !== 0) return;
    globalThis.gc();
    report(`Parsed ${modules} modules`);
  },
  buildEnd() { globalThis.gc(); report("Parsed bundle graph"); },
  renderStart() { globalThis.gc(); report("Rendering bundles"); },
  generateBundle() { report("Writing bundles"); },
};
await build({
  ...config,
  build: { ...config.build, emptyOutDir: true, rollupOptions: { ...config.build.rollupOptions, maxParallelFileOps: 2 } },
  worker: { ...config.worker, rollupOptions: { ...config.worker?.rollupOptions, maxParallelFileOps: 2 }, ...(phaseTrace ? { plugins: phaseTrace.workers(config.worker?.plugins) } : {}) },
  plugins: [...(config.plugins ?? []), progress, ...(phaseTrace ? [phaseTrace.parent] : [])],
  configFile: false,
  mode: release.mode,
  logLevel: "warn",
});
phaseTrace?.mark("build-complete");
report("Bundle written");
