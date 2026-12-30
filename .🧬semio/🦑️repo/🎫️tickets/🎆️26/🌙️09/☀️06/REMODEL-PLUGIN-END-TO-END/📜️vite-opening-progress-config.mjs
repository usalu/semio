/** 🧰️ Builds the pinned Remodel shell with an exact in-memory opening progress overlay. */
import { realpath } from "node:fs/promises";
import { join, normalize } from "node:path";
import { pathToFileURL } from "node:url";
import { shellRoot, sourceOverlay } from "./📜️pinned-opening-progress-overlay.mjs";
import { importProgressPlugin, sourceOverlay as importSourceOverlay } from "./📜️pinned-import-progress-overlay.mjs";

export function openingProgressPlugin(sources) {
  const exact = new Map(sources.map(source => [normalize(source.path), source]));
  const loaded = new Set();
  return {
    name: "semio-remodel-opening-progress",
    enforce: "pre",
    buildStart() { loaded.clear(); },
    transform(original, id) {
      const path = normalize(id.split("?", 1)[0]);
      const source = exact.get(path);
      if (!source) return null;
      if (original !== source.original) this.error(`pinned opening source changed before transform: ${path}`);
      loaded.add(path);
      return { code: source.code, map: null };
    },
    buildEnd(error) {
      if (error === undefined && loaded.size !== exact.size) {
        this.error(`opening progress matched ${loaded.size} of ${exact.size} pinned modules`);
      }
    },
  };
}

export default async function configure(env) {
  if (!process.env.SEMIO_PLAYGROUND_COPY) throw new Error("pinned Playground source root is required");
  const copy = await realpath(process.env.SEMIO_PLAYGROUND_COPY);
  const original = join(copy, "✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🏗️builder/🌐️vite/🟦️.ts");
  const mounted = process.env.SEMIO_REMODEL_OPENING_PROGRESS === "1";
  const fileImport = process.env.SEMIO_REMODEL_EXPLICIT_IMPORT_PROGRESS === "1";
  const inputs = await Promise.all([
    mounted ? sourceOverlay(join(copy, shellRoot)) : [],
    fileImport ? importSourceOverlay(copy) : [],
  ]);
  const [mountedSources, importSources] = inputs;
  const paths = inputs.flat().map(source => normalize(source.path));
  if (new Set(paths).size !== paths.length) throw new Error("pinned progress transforms overlap");
  const overlays = [mounted && openingProgressPlugin(mountedSources), fileImport && importProgressPlugin(importSources)].filter(Boolean);
  const { default: config } = await import(pathToFileURL(original).href);
  const resolved = await (typeof config === "function" ? config(env) : config);
  return { ...resolved, plugins: [...overlays, ...(resolved.plugins ?? [])] };
}
