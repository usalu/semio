/** 🧊️ The 3D code is split from the 2D path: the release build puts the viewer, the stage, the volume module, the kernel (schema, tessellation, validation), the axonometric depiction and the GLB, FBX and bundle encoders into chunks of their own that the entry loads only on demand, and the entry carries none of them; the oracle is what Rollup drops under the declared side-effect freedom and the chunk graph it records for the release build.
 * @see ./🥒️.feature — the scenarios
 * @see ../../🏗️builder/🌐️vite/🟦️.ts — `staffageModelPipeline` and the site configuration
 * @see https://rollupjs.org/configuration-options/#treeshake-modulesideeffects — what Rollup drops */
import { mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { build, type PluginOption } from "vite";
import { expect } from "vitest";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { repositoryCachePartitionRootDataV1 } from "../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import { staffageModelPipeline } from "../../🏗️builder/🌐️vite/🟦️.ts";

const repository = resolve(import.meta.dirname, "../../../../../..");
const staffage = resolve(repository, "🎓️teaching/🏛️architecture/🧍️staffage");
const config = resolve(staffage, "🌐️site/🏗️builder/🌐️vite/🟦️.ts");
const MARKERS = ["#version 300 es", "KHR_materials_variants", "FBXHeaderExtension", "semio-stage", "staffage volume/v2", "Removing hidden surfaces", "semio.model/v1", "manifest-dimension-mismatch"];
const PIPELINE = ["🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🟦️.ts", "🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🧊️glb/🟦️.ts", "🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🎬️fbx/🟦️.ts", "🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🗿️model/🟦️.ts", "🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🗜️zip/📦️models/🟦️.ts", "🧰️framework/🔨️modules/🧊️3d/🗿️model/🖥️viewer/🟦️.ts"];
const OTHERS = ["🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🖼️svg/🟦️.ts", "🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts", "🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/🧍️figure/🟦️.tsx"];

type Chunk = { readonly fileName: string; readonly code: string; readonly isEntry: boolean; readonly imports: readonly string[]; readonly dynamicImports: readonly string[] };

type Release = { readonly html: string; readonly chunks: readonly Chunk[] };

let built: Promise<Release> | undefined;

function release(): Promise<Release> {
  built ??= (async () => {
    const out = mkdtempSync(join(tmpdir(), "staffage-split-"));
    process.env.SEMIO_VITE_CACHE_DIRECTORY = `${repositoryCachePartitionRootDataV1(resolve(staffage, "../../.."), "products")}/vite-staffage-split`;
    const graph = new Map<string, { isEntry: boolean; imports: readonly string[]; dynamicImports: readonly string[] }>();
    const observer = {
      name: "staffage-rollup-observer",
      generateBundle: (_options: unknown, bundle: Record<string, { type: string; fileName: string; isEntry?: boolean; imports?: string[]; dynamicImports?: string[] }>) => {
        for (const file of Object.values(bundle)) if (file.type === "chunk") graph.set(file.fileName, { isEntry: file.isEntry === true, imports: file.imports ?? [], dynamicImports: file.dynamicImports ?? [] });
      },
    } as PluginOption;
    try {
      await build({ configFile: config, mode: "release", logLevel: "silent", plugins: [observer], build: { outDir: out, emptyOutDir: true, write: true } });
      const chunks = readdirSync(join(out, "assets")).filter((name) => name.endsWith(".js") && !name.startsWith("🔣️")).map((name) => ({ fileName: `assets/${name}`, code: readFileSync(join(out, "assets", name), "utf8"), ...(graph.get(`assets/${name}`) ?? { isEntry: false, imports: [], dynamicImports: [] }) }));
      return { html: readFileSync(join(out, "index.html"), "utf8"), chunks };
    } finally {
      rmSync(out, { recursive: true, force: true });
    }
  })();
  return built;
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    classification: {
      subject: () => {
        const free = (path: string): boolean => staffageModelPipeline(resolve(repository, path));
        for (const path of PIPELINE) expect(free(path), path).toBe(true);
        for (const path of OTHERS) expect(free(path), path).toBe(false);
        return { projection: { declaredFree: Object.fromEntries([...PIPELINE, ...OTHERS].map((path) => [path, free(path)])) } };
      },
      oracle: async () => {
        const directory = mkdtempSync(join(tmpdir(), "staffage-side-effects-"));
        try {
          const entry = join(directory, "entry.js");
          const modules = [...PIPELINE, ...OTHERS].map((path) => join(directory, path));
          for (const file of modules) {
            mkdirSync(dirname(file), { recursive: true });
            writeFileSync(file, `globalThis[${JSON.stringify(file)}] = true;\n`);
          }
          writeFileSync(entry, modules.map((file) => `import ${JSON.stringify(file)};\n`).join(""));
          const output = await build({ configFile: false, envFile: false, logLevel: "silent", root: directory, cacheDir: join(directory, ".cache"), build: { write: false, minify: false, rollupOptions: { input: entry, treeshake: { moduleSideEffects: (id: string) => !staffageModelPipeline(id) } } } });
          const code = (Array.isArray(output) ? output : [output]).flatMap((result) => ("output" in result ? result.output : [])).map((file) => ("code" in file ? file.code : "")).join("\n");
          return { projection: { declaredFree: Object.fromEntries([...PIPELINE, ...OTHERS].map((path, index) => [path, !code.includes(JSON.stringify(modules[index]).slice(1, -1))])) } };
        } finally {
          rmSync(directory, { recursive: true, force: true });
        }
      },
    },
    "release-build": {
      subject: async () => {
        const { html, chunks } = await release();
        const entry = /src="\/assets\/([^"]+\.js)"/u.exec(html)![1]!;
        const has = (needle: string): string[] => chunks.filter((chunk) => chunk.code.includes(needle)).map((chunk) => chunk.fileName.replace(/^assets\//u, ""));
        for (const marker of MARKERS) {
          expect(has(marker), marker).not.toContain(entry);
          expect(has(marker).length, marker).toBeGreaterThan(0);
        }
        return { projection: { markers: MARKERS.map((marker) => ({ marker, heldByEntry: has(marker).includes(entry), heldByChunk: has(marker).length > 0 })) } };
      },
      oracle: async () => {
        const { chunks } = await release();
        const byName = new Map(chunks.map((chunk) => [chunk.fileName, chunk]));
        const reachable = (dynamic: boolean) => {
          const seen = new Set(chunks.filter((chunk) => chunk.isEntry).map((chunk) => chunk.fileName));
          for (const name of seen) {
            const chunk = byName.get(name);
            if (!chunk) continue;
            for (const next of chunk.imports) seen.add(next);
            if (dynamic) for (const next of chunk.dynamicImports) seen.add(next);
          }
          return seen;
        };
        const initial = reachable(false);
        const lazy = reachable(true);
        for (const name of initial) lazy.delete(name);
        return { projection: { markers: MARKERS.map((marker) => { const holders = chunks.filter((chunk) => chunk.code.includes(marker)).map((chunk) => chunk.fileName); return { marker, heldByEntry: holders.some((name) => initial.has(name)), heldByChunk: holders.some((name) => lazy.has(name)) }; }) } };
      },
    },
  },
});
