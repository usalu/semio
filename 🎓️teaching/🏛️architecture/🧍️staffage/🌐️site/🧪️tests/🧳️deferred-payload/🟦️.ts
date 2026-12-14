/** 🧳️ Subject of the deferred release payload: the Vite plugin that serves catalog assets and renditions as markers and swaps the payloads into the rendered chunks; the oracle is Rollup, run by Vite, over the same plugin without deferral.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../../🎯️targets/⚛️react/🌐️vite/🟦️.ts — the plugin
 * @see https://rollupjs.org/configuration-options/ — Rollup
 */
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { build, type PluginOption } from "vite";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { STAFFAGE_ASSET_QUERY, STAFFAGE_RENDITION_QUERY, staffageAssetVitePlugin } from "../../../🎯️targets/⚛️react/🌐️vite/🟦️.ts";

const fixture = resolve(import.meta.dirname, "../../../🧫️fixtures/👤️sample-figure/🔣️.json");

async function inTemporaryDirectory<T>(use: (directory: string) => Promise<T>): Promise<T> {
  const directory = mkdtempSync(join(tmpdir(), "staffage-deferred-"));
  try {
    return await use(directory);
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
}

async function bundle(directory: string, imports: readonly string[], deferred: boolean): Promise<{ name: string; bytes: number; sha256: string; code: string }[]> {
  const entry = join(directory, "entry.js");
  writeFileSync(entry, `globalThis.staffageModules = [${imports.map((id) => `() => import(${JSON.stringify(id)})`).join(", ")}];`);
  const result = await build({
    configFile: false,
    envFile: false,
    logLevel: "silent",
    root: directory,
    cacheDir: join(directory, ".cache"),
    plugins: [staffageAssetVitePlugin(true, { threads: 1, deferred }) as unknown as PluginOption],
    build: { write: false, minify: false, target: "esnext", reportCompressedSize: false, modulePreload: false, rollupOptions: { input: entry, output: { entryFileNames: "[name].js", chunkFileNames: "[name].js" } } },
  });
  const outputs = (Array.isArray(result) ? result : [result as { output: { type: string; fileName: string; code?: string }[] }]).flatMap((one) => ("output" in one ? one.output : []));
  return outputs.filter((file) => file.type === "chunk").map((file) => ({ name: file.fileName, bytes: Buffer.byteLength(file.code!), sha256: createHash("sha256").update(file.code!).digest("hex"), code: file.code! })).sort((left, right) => left.name.localeCompare(right.name));
}

const renditionIn = (directory: string): string => {
  const folder = join(directory, "🎭️styles", "retro");
  mkdirSync(folder, { recursive: true });
  const file = join(folder, "🔣️.json");
  writeFileSync(file, `{\n  "version": "semio.staffage-style/v1",\n  "rendition": { "asset": "sample", "style": "retro", "note": "Kopfhörer ⚙" }\n}\n`);
  return file;
};

const bundled = (deferred: boolean) => inTemporaryDirectory(async (directory) => {
  const chunks = await bundle(directory, [fixture + STAFFAGE_ASSET_QUERY, renditionIn(directory) + STAFFAGE_RENDITION_QUERY], deferred);
  return { chunks: chunks.map(({ name, bytes, sha256 }) => ({ name, bytes, sha256 })), chunkCount: chunks.length, markersLeft: chunks.some(({ code }) => code.includes("STAFFAGE_DEFERRED:")) };
});

const rejected = (deferred: boolean) => inTemporaryDirectory(async (directory) => {
  const file = join(directory, "invalid.json");
  const authored = JSON.parse(readFileSync(fixture, "utf8")) as { asset: { dimensions: Record<string, number> } };
  writeFileSync(file, JSON.stringify({ ...authored, asset: { ...authored.asset, dimensions: { ...authored.asset.dimensions, heightM: 0 } } }));
  let message = "";
  try {
    await bundle(directory, [file + STAFFAGE_ASSET_QUERY], deferred);
  } catch (error) {
    message = (error as Error).message.replaceAll(directory, "<directory>").replace(/staffage-deferred-[A-Za-z0-9]+/gu, "<directory-name>");
  }
  return { rejects: message !== "", message };
});

async function served(deferred: boolean): Promise<{ module: string }> {
  const plugin = staffageAssetVitePlugin(false, { deferred });
  try {
    plugin.configureServer?.({ httpServer: { once: () => undefined }, config: { base: "/" }, watcher: { on: () => undefined }, middlewares: { use: () => undefined } } as never);
    const id = plugin.resolveId?.(fixture + STAFFAGE_ASSET_QUERY) as string;
    const module = (await (plugin.load as (this: { addWatchFile: (file: string) => void }, id: string) => Promise<string> | string).call({ addWatchFile: () => undefined }, id)) as string;
    return { module };
  } finally {
    await plugin.closeBundle?.();
  }
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    bundle: { subject: async () => ({ projection: await bundled(true) }), oracle: async () => ({ projection: await bundled(false) }) },
    gate: { subject: async () => ({ projection: await rejected(true) }), oracle: async () => ({ projection: await rejected(false) }) },
    "dev-server": { subject: async () => ({ projection: await served(true) }), oracle: async () => ({ projection: await served(false) }) },
  },
});
