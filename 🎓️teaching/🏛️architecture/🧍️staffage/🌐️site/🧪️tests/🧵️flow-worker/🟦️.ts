/** 🧵️ The air flow worker is bundled apart from the page, with the worker plugins of the site alone: it reaches the library through its barrel, so the Node cast exporter must be replaced there too, or the release build stops at the first Node built-in; the oracle is what Rollup lists and Vite warns of for the same bundle.
 * @see ./🥒️.feature — the scenarios
 * @see ../../🏗️builder/🌐️vite/🟦️.ts — `staffageBrowserCastVitePlugin` and the `worker.plugins` of the site
 * @see ../../../🎯️targets/⚛️react/🔨️modules/🌊️flow/🧵️server/worker.ts — the worker entry
 * @see https://vite.dev/guide/troubleshooting.html#module-externalized-for-browser-compatibility — the warning */
import { mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, relative, resolve } from "node:path";
import { build } from "vite";
import { expect } from "vitest";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { repositoryCachePartitionRootDataV1 } from "../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import site from "../../🏗️builder/🌐️vite/🟦️.ts";

const staffage = resolve(import.meta.dirname, "../../..");
const cast = resolve(staffage, "🔨️modules/📤️export/🎭️cast/🟦️.ts");
const stub = resolve(staffage, "🌐️site/🏗️builder/🌐️vite/🌐️cast-stub.ts");
const worker = resolve(staffage, "🎯️targets/⚛️react/🔨️modules/🌊️flow/🧵️server/worker.ts");
const VITE_WARNING = /Module "([^"]+)" has been externalized for browser compatibility, imported by "([^"]+)"/gu;
const NODE_BUILT_IN = /__vite-browser-external|from\s*["']node:/u;

const noResolver = { resolve: async () => null };

async function configuration() {
  process.env.SEMIO_VITE_CACHE_DIRECTORY = join(repositoryCachePartitionRootDataV1(resolve(staffage, "../../.."), "products"), "vite-staffage-worker");
  return await site({ command: "build", mode: "release" });
}

type Chunk = { type: string; code?: string; moduleIds?: readonly string[] };

async function bundled(entry: string, config: Awaited<ReturnType<typeof configuration>>, logged: string[] = []): Promise<Chunk[]> {
  const logger = { info: () => undefined, warn: (message: string) => void logged.push(message), warnOnce: (message: string) => void logged.push(message), error: () => undefined, clearScreen: () => undefined, hasErrorLogged: () => false, hasWarned: false };
  const output = await build({ configFile: false, envFile: false, root: staffage, customLogger: logger, plugins: config.worker?.plugins?.() as never, resolve: config.resolve as never, build: { write: false, minify: false, rollupOptions: { input: entry } } });
  return (Array.isArray(output) ? output : [output]).flatMap((result) => ("output" in result ? (result.output as Chunk[]) : []));
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "worker-plugins": {
      subject: async () => {
        const config = await configuration();
        const resolved = await Promise.all((config.worker?.plugins?.() ?? []).flat().map((plugin) => plugin.resolveId?.call(noResolver, cast)));
        expect(resolved).toContain(stub);
        expect(await Promise.all((config.plugins ?? []).flat().map((plugin) => "resolveId" in plugin && plugin.name === "staffage-browser-cast" ? plugin.resolveId?.call(noResolver, cast) : null))).toContain(stub);
        return { projection: { stubIncluded: resolved.includes(stub), castIncluded: resolved.includes(cast) } };
      },
      oracle: async () => {
        const config = await configuration();
        const directory = realpathSync(mkdtempSync(join(tmpdir(), "staffage-worker-cast-")));
        try {
          const entry = join(directory, "entry.js");
          writeFileSync(entry, `import * as cast from ${JSON.stringify(cast)};\nglobalThis.cast = cast;\n`);
          const ids = (await bundled(entry, config)).flatMap((chunk) => chunk.moduleIds ?? []);
          return { projection: { stubIncluded: ids.includes(stub), castIncluded: ids.includes(cast) } };
        } finally {
          rmSync(directory, { recursive: true, force: true });
        }
      },
    },
    "worker-bundle": {
      subject: async () => {
        const chunks = await bundled(worker, await configuration());
        const code = chunks.map((chunk) => chunk.code ?? "").join("\n");
        expect(code).toContain("postMessage");
        expect(code).not.toMatch(NODE_BUILT_IN);
        return { projection: { bundled: chunks.some((chunk) => chunk.type === "chunk"), externalized: [] } };
      },
      oracle: async () => {
        const logged: string[] = [];
        const chunks = await bundled(worker, await configuration(), logged);
        const externalized = [...logged.join("\n").matchAll(VITE_WARNING)].map(([, module, importer]) => ({ module: module!, importer: relative(staffage, importer!) })).sort((left, right) => left.module.localeCompare(right.module));
        return { projection: { bundled: chunks.some((chunk) => chunk.type === "chunk"), externalized } };
      },
    },
  },
});
