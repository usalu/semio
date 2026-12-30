/** 🗃️ Builds the Remodel shell with the component module taken from a private folder instead of the shared release modules. */
import { realpath } from "node:fs/promises";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

export default async function configure(env) {
  const modules = process.env.SEMIO_REMODEL_PRIVATE_MODULES, copyRoot = process.env.SEMIO_PLAYGROUND_COPY;
  if (!modules || !copyRoot) throw new Error("private modules folder and pinned Playground source root are required");
  const copy = await realpath(copyRoot), load = path => import(pathToFileURL(path).href);
  const progress = process.env.SEMIO_REMODEL_OPENING_PROGRESS === "1" || process.env.SEMIO_REMODEL_EXPLICIT_IMPORT_PROGRESS === "1";
  const { default: config } = await load(progress ? join(import.meta.dirname, "📜️vite-opening-progress-config.mjs") : join(copy, "✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🏗️builder/🌐️vite/🟦️.ts"));
  const resolved = await (typeof config === "function" ? config(env) : config);
  const os = join(copy, "🧰️framework/🛍️products/💻️os/🔨️modules");
  const { productionBrowserSources } = await load(join(os, "🧑‍💻dev/🚚️distribution/🔌️components/🟦️.ts"));
  const { browserArtifactVitePlugin } = await load(join(os, "🔌️plugin/📦️packages/🦀️rust/🌐️browser-bundle/📦️distribution/⚡️vite/🟦️.ts"));
  const sources = productionBrowserSources(copy, { version: 1, profile: "release", components: [{ pluginId: "remodel", role: "plugin", cratePath: "🌎️hub/🧩️compositions/📸️remodel/🧩️component/📦️packages/🦀️rust", directoryName: "📸️remodel" }] })
    .map(source => source.destination === "🔌️plugin-modules/📸️remodel" ? { ...source, root: join(modules, "📸️remodel") } : source);
  if (!sources.some(source => source.root === join(modules, "📸️remodel"))) throw new Error("the private Remodel module was not selected");
  const plugins = (await Promise.all(resolved.plugins ?? [])).flat(Infinity);
  const shipped = plugins.findIndex(plugin => plugin?.name === "semio-production-browser-artifacts");
  if (shipped < 0) throw new Error("production browser artifact plugin is missing from the shell configuration");
  plugins[shipped] = { ...browserArtifactVitePlugin(sources, { gzipComponentCores: true }), name: "semio-private-browser-artifacts" };
  return { ...resolved, plugins };
}
