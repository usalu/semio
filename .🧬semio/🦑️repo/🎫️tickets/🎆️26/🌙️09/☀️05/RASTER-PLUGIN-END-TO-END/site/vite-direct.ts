/** 📦️ The release bundle of a bundle tree: the Raster variant's own Vite config, without the repository launcher and its per-checkout cache images.
 * <bun> <this file> <tree> */
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const launcherRoot = process.cwd();
const tree = resolve(process.argv[2]!);
process.chdir(tree);
const load = (path: string) => import(pathToFileURL(join(tree, path)).href);
const os = "🧰️framework/🛍️products/💻️os/🔨️modules", variant = "✏️s/🧑‍💻dev/🎭️variants/🖨️raster";
const releaseEnvironment = { SEMIO_PLUGIN: "raster", SEMIO_RENDERER: "react", SEMIO_BUILD_MODE: "release", SEMIO_STATIC_SITE: "1", S_DATA_DIR: "/semio", SEMIO_PLUGIN_CATALOG: join(tree, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated"), SEMIO_VITE_CACHE_DIRECTORY: join(tree, ".cache/b/p/m/vite/raster-release") };
Object.assign(process.env, releaseEnvironment);
const option = process.argv[3];
if (option === "--check-inputs") {
  const { linkDistributionEntry } = await load(`${os}/🧑‍💻dev/🚚️distribution/🔗️linkage/🟦️.ts`);
  const linked = await linkDistributionEntry({ workspace: tree, entry: join(tree, variant, "🚀️entry/🟦️.ts"), rendererRoot: join(tree, os, "🧑‍💻dev"), renderer: "react" });
  if (linked.problems.length) throw new Error(`The browser entry does not link:\n${linked.problems.join("\n")}`);
  const { assertShardCurrentV1 } = await import("./shard-current.ts");
  await assertShardCurrentV1(tree);
  process.exit(0);
}
if (option !== undefined && option !== "--node" && option !== "--measure-unminified" && option !== "--emit-unminified") throw Error("Unknown Vite argument: " + option);
const preflight = Bun.spawn([process.execPath, import.meta.path, tree, "--check-inputs"], { stdout: "inherit", stderr: "inherit" });
if (await preflight.exited !== 0) throw new Error("Raster browser input validation failed");
const site = JSON.parse(readFileSync(join(tree, variant, "🌐️site/🔣️.json"), "utf8"));
const { siteEngineEnvironmentV1 } = await load(`${os}/🧑‍💻dev/🚚️distribution/🧩️engines/🟦️.ts`);
Object.assign(process.env, siteEngineEnvironmentV1(site, process.env));
if (option === "--node") {
  const script = fileURLToPath(new URL("./vite-node.mjs", import.meta.url));
  const environment = JSON.stringify({ ...releaseEnvironment, SEMIO_SITE_ENGINES: process.env.SEMIO_SITE_ENGINES });
  const child = Bun.spawn(["repo", "tools", "exec", "--light", "node", "--", "--experimental-transform-types", "--expose-gc", "--max-old-space-size=2350", script, tree, environment], { cwd: launcherRoot, stdout: "inherit", stderr: "inherit" });
  process.exit(await child.exited);
}
const { default: config } = await load(`${variant}/🏗️builder/🌐️vite/🟦️.ts`);
const { build } = await import(createRequire(join(tree, "package.json")).resolve("vite"));
const started = Date.now();
const resolved = await config({ command: "build", mode: "release" });
const measureUnminified = option === "--measure-unminified";
const emitUnminified = option === "--emit-unminified";
const buildOptions = measureUnminified || emitUnminified ? {
  ...resolved.build,
  ...(measureUnminified ? { outDir: fileURLToPath(new URL("../🗑️generated/vite-unminified/", import.meta.url)), emptyOutDir: true } : {}),
  minify: false as const,
  cssMinify: false as const,
} : resolved.build;
const peak = () => Math.round(process.resourceUsage().maxRSS / 1024);
const report = (stage: string) => {
  const resident = peak();
  console.log(`${stage}; Bun peak resident ${resident} MiB`);
  if (measureUnminified && resident > 3072) throw Error(`Unminified Vite measurement exceeded 3072 MiB at ${stage}`);
};
let modules = 0;
const progress = {
  name: "raster-release-progress",
  moduleParsed() {
    if (++modules % 500 !== 0) return;
    Bun.gc(true);
    report(`Parsed ${modules} modules`);
  },
  buildEnd() { Bun.gc(true); report("Parsed bundle graph"); },
  renderStart() { Bun.gc(true); report("Rendering bundles"); },
  generateBundle() { report("Writing bundles"); },
};
await build({
  ...resolved,
  build: { ...buildOptions, emptyOutDir: true, rollupOptions: { ...buildOptions?.rollupOptions, maxParallelFileOps: 2 } },
  worker: { ...resolved.worker, rollupOptions: { ...resolved.worker?.rollupOptions, maxParallelFileOps: 2 } },
  plugins: [...(resolved.plugins ?? []), progress],
  configFile: false,
  mode: "release",
  logLevel: "warn",
});
console.log(`Bundle written in ${Math.round((Date.now() - started) / 1000)} s; Bun peak resident ${peak()} MiB`);
