/** 🧳️ Subject of the deferred release payload: the Vite plugin that serves catalog assets and renditions as markers and swaps the payloads into the rendered chunks; the oracle is Rollup, run by Vite, over the same plugin without deferral.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../../🎯️targets/⚛️react/🌐️vite/🟦️.ts — the plugin
 * @see https://rollupjs.org/configuration-options/ — Rollup
 */
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join, resolve } from "node:path";
import { build, type PluginOption } from "vite";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { STAFFAGE_ASSET_QUERY, STAFFAGE_RENDITION_QUERY, STAFFAGE_SWAP_SUFFIX, STAFFAGE_UNFINISHED_MARK, staffageAssetVitePlugin } from "../../../🎯️targets/⚛️react/🌐️vite/🟦️.ts";

const fixture = resolve(import.meta.dirname, "../../../🧫️fixtures/👤️sample-figure/🔣️.json");

async function inTemporaryDirectory<T>(use: (directory: string) => Promise<T>): Promise<T> {
  const directory = mkdtempSync(join(tmpdir(), "staffage-deferred-"));
  try {
    return await use(directory);
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
}

async function bundle(directory: string, imports: readonly string[], deferred: boolean, writing?: { readonly outDir: string; readonly plugins: readonly PluginOption[] }): Promise<{ name: string; bytes: number; sha256: string; code: string }[]> {
  const entry = join(directory, "entry.js");
  writeFileSync(entry, `globalThis.staffageModules = [${imports.map((id) => `() => import(${JSON.stringify(id)})`).join(", ")}];`);
  const result = await build({
    configFile: false,
    envFile: false,
    logLevel: "silent",
    root: directory,
    cacheDir: join(directory, ".cache"),
    plugins: [staffageAssetVitePlugin(true, { threads: 1, deferred }) as unknown as PluginOption, ...(writing?.plugins ?? [])],
    build: { write: writing !== undefined, ...(writing && { outDir: writing.outDir, emptyOutDir: true }), minify: false, target: "esnext", reportCompressedSize: false, modulePreload: false, rollupOptions: { input: entry, output: { entryFileNames: "[name].js", chunkFileNames: "[name].js" } } },
  });
  const outputs: { type: string; fileName: string; code?: string }[] = (Array.isArray(result) ? result : [result]).flatMap((one) => ("output" in one ? one.output : []));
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

const MARKER = "STAFFAGE_DEFERRED:";

const filesIn = (directory: string, base = directory): { name: string; bytes: number; sha256: string }[] => readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
  const path = join(directory, entry.name);
  if (entry.isDirectory()) return filesIn(path, base);
  const content = readFileSync(path);
  return [{ name: path.slice(base.length + 1), bytes: content.length, sha256: createHash("sha256").update(content).digest("hex") }];
}).sort((left, right) => left.name.localeCompare(right.name));

const markerFilesIn = (directory: string): string[] => filesIn(directory).filter(({ name }) => readFileSync(join(directory, name), "utf8").includes(MARKER)).map(({ name }) => name);

const afterWriting = (deferred: boolean) => inTemporaryDirectory(async (directory) => {
  const outDir = join(directory, "out");
  const witnessed: { onDisk: boolean; inBundle: boolean }[] = [];
  const witness: PluginOption = {
    name: "witness",
    writeBundle: {
      order: "pre",
      handler(options: { dir?: string }, written: Record<string, { type: string; fileName: string; code?: string }>) {
        for (const file of Object.values(written)) if (file.type === "chunk") witnessed.push({ onDisk: readFileSync(join(options.dir!, file.fileName), "utf8").includes(MARKER), inBundle: file.code!.includes(MARKER) });
      },
    },
  } as PluginOption;
  await bundle(directory, [fixture + STAFFAGE_ASSET_QUERY, renditionIn(directory) + STAFFAGE_RENDITION_QUERY], deferred, { outDir, plugins: [witness] });
  if (deferred && !witnessed.some(({ onDisk, inBundle }) => onDisk && inBundle)) throw new Error("the chunks were not written with markers and the bundle did not hold markers when the writing ended");
  const files = filesIn(outDir);
  return { files, markersLeft: markerFilesIn(outDir).length > 0, strayFiles: files.filter(({ name }) => name.endsWith(STAFFAGE_SWAP_SUFFIX) || name === STAFFAGE_UNFINISHED_MARK).map(({ name }) => name) };
});

const failing = (deferred: boolean) => inTemporaryDirectory(async (directory) => {
  const outDir = join(directory, "out");
  const rendition = renditionIn(directory);
  const vanish = (hook: "buildStart" | "writeBundle"): PluginOption => ({ name: "vanish", [hook]: hook === "buildStart" ? () => rmSync(rendition) : { order: "pre", handler: () => rmSync(rendition) } }) as PluginOption;
  let message = "";
  try {
    await bundle(directory, [rendition + STAFFAGE_RENDITION_QUERY], deferred, { outDir, plugins: [vanish(deferred ? "writeBundle" : "buildStart")] });
  } catch (error) {
    message = (error as Error).message;
  }
  if (deferred) {
    if (!existsSync(join(outDir, STAFFAGE_UNFINISHED_MARK))) throw new Error("the failed build left no unfinished mark");
    if (markerFilesIn(outDir).length === 0) throw new Error("the failed build left no chunk with its marker");
    if (filesIn(outDir).some(({ name }) => name.endsWith(STAFFAGE_SWAP_SUFFIX))) throw new Error("the failed build left a temporary file");
  }
  return { rejects: message !== "", namesRendition: message.includes(join("retro", basename(rendition))) };
});

const changedInput = (deferred: boolean, styled: boolean) => inTemporaryDirectory(async (directory) => {
  const outDir = join(directory, "out");
  const file = styled ? renditionIn(directory) : join(directory, "asset.json");
  if (!styled) writeFileSync(file, readFileSync(fixture));
  const replacement = JSON.parse(readFileSync(file, "utf8"));
  if (styled) replacement.rendition.note = "changedAfterLoad";
  else replacement.asset.title.en = "changedAfterLoad";
  const change: PluginOption = { name: "change-source", writeBundle: { order: "pre", handler: () => writeFileSync(file, JSON.stringify(replacement)) } };
  try {
    await bundle(directory, [file + (styled ? STAFFAGE_RENDITION_QUERY : STAFFAGE_ASSET_QUERY)], deferred, { outDir, plugins: [change] });
  } catch (error) {
    if (!deferred || !String(error).includes(file) || !existsSync(join(outDir, STAFFAGE_UNFINISHED_MARK))) throw error;
    return false;
  }
  return filesIn(outDir).some(({ name }) => readFileSync(join(outDir, name), "utf8").includes("changedAfterLoad"));
});

const replacements = async (deferred: boolean) => ({ projection: { asset: await changedInput(deferred, false), rendition: await changedInput(deferred, true) } });

async function served(deferred: boolean): Promise<{ module: string }> {
  const plugin = staffageAssetVitePlugin(false, { deferred });
  try {
    plugin.configureServer?.({ httpServer: { once: () => undefined }, config: { base: "/" }, watcher: { on: () => undefined }, middlewares: { use: () => undefined } } as never);
    const id = await plugin.resolveId?.call({ resolve: async () => null }, fixture + STAFFAGE_ASSET_QUERY);
    if (typeof id !== "string") throw new Error("Expected an asset module");
    const module = (await (plugin.load as (this: { addWatchFile: (file: string) => void }, id: string) => Promise<string> | string).call({ addWatchFile: () => undefined }, id)) as string;
    return { module };
  } finally {
    await plugin.closeBundle?.();
  }
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "changed-input": { subject: () => replacements(true), oracle: () => replacements(false) },
    bundle: { subject: async () => ({ projection: await bundled(true) }), oracle: async () => ({ projection: await bundled(false) }) },
    gate: { subject: async () => ({ projection: await rejected(true) }), oracle: async () => ({ projection: await rejected(false) }) },
    "after-write": { subject: async () => ({ projection: await afterWriting(true) }), oracle: async () => ({ projection: await afterWriting(false) }) },
    failure: { subject: async () => ({ projection: await failing(true) }), oracle: async () => ({ projection: await failing(false) }) },
    "dev-server": { subject: async () => ({ projection: await served(true) }), oracle: async () => ({ projection: await served(false) }) },
  },
});
