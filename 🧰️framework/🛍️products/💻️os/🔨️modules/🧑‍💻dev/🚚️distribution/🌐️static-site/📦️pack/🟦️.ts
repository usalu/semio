/** 📦️ Turns a finished single-app distribution into static-host files: large programs split into compressed parts, the local routes prepended to every script and the boot screen in front of the application. */
import { createHash } from "node:crypto";
import { lstat, mkdir, readdir, readFile, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { gzipSync } from "node:zlib";
import type { StaticSiteManifest, StaticSiteSplitFile } from "../🛰️routes/🟦️.ts";

export type StaticSiteNotices = Readonly<{ license: string; modules: string; packages: readonly string[]; files?: readonly string[] }>;
export type StaticSitePackInput = Readonly<{
  source: string;
  out: string;
  splitAboveBytes?: number;
  partBytes?: number;
  notices?: StaticSiteNotices;
  signal?: AbortSignal;
  progress?: (row: Readonly<{ done: number; total: number; path: string }>) => void;
}>;

const PART_BYTES = 20 * 1024 * 1024;
const fail = (en: string, de: string): never => { throw new Error(`${en} / ${de}`); };

async function files(root: string, prefix = ""): Promise<string[]> {
  const found: string[] = [];
  for (const entry of await readdir(join(root, prefix), { withFileTypes: true })) {
    const path = `${prefix}${entry.name}`;
    if (entry.isDirectory()) found.push(...await files(root, `${path}/`));
    else if (entry.isFile()) found.push(path);
    else fail(`Only plain files can be packed: ${path}`, `Nur gewöhnliche Dateien sind packbar: ${path}`);
  }
  return found.sort();
}

/** 🏗️ One boot script for the browser, built from its owned source with the site manifest inlined. */
async function script(entry: string, manifest: StaticSiteManifest): Promise<string> {
  const built = await Bun.build({ entrypoints: [join(import.meta.dir, "..", entry)], format: "iife", target: "browser", define: { __SEMIO_SITE__: JSON.stringify(manifest) } });
  if (!built.success) fail(`Cannot build ${entry}: ${built.logs.join("; ")}`, `${entry} lässt sich nicht bauen`);
  return built.outputs[0]!.text();
}

/** ⚖️ The licence text of every named runtime package and of each package it depends on, read from the installed modules. */
export async function staticSiteNotices(modules: string, names: readonly string[]): Promise<string> {
  const seen = new Map<string, string>(), queue = [...names];
  while (queue.length) {
    const name = queue.shift()!;
    if (seen.has(name)) continue;
    const folder = join(modules, ...name.split("/"));
    const manifest = JSON.parse(await readFile(join(folder, "package.json"), "utf8"));
    const texts = await Promise.all((await readdir(folder)).filter(file => /^(licen[cs]e|notice|copying)/iu.test(file)).sort().map(file => readFile(join(folder, file), "utf8")));
    seen.set(name, `## ${name} ${manifest.version} (${typeof manifest.license === "string" ? manifest.license : "see text"})\n\n${texts.map(text => text.trim()).join("\n\n") || "The package ships no licence file."}\n`);
    queue.push(...Object.keys(manifest.dependencies ?? {}));
  }
  return [...seen.keys()].sort().map(name => seen.get(name)!).join("\n");
}

/** 📦️ Writes the packed site into a folder that does not exist yet and returns its manifest.
 * @see ../🛰️routes/🟦️.ts */
export async function packStaticSite(input: StaticSitePackInput): Promise<StaticSiteManifest> {
  const { source, out } = input, partBytes = input.partBytes ?? PART_BYTES, splitAbove = input.splitAboveBytes ?? PART_BYTES;
  if (await lstat(out).then(() => true, () => false)) fail(`Output folder exists already: ${out}`, `Ausgabeordner existiert bereits: ${out}`);
  const paths = await files(source);
  if (!paths.includes("index.html")) fail("The build has no index.html", "Dem Build fehlt index.html");
  if (paths.some(path => path.startsWith("semio-"))) fail("The build is packed already", "Der Build ist bereits gepackt");
  const split: StaticSiteSplitFile[] = [], scripts: string[] = [], entries: string[] = [], pages = new Map<string, string>();
  const put = async (path: string, content: string | Uint8Array): Promise<void> => { await mkdir(dirname(join(out, path)), { recursive: true }); await writeFile(join(out, path), content); };
  for (const [done, path] of paths.entries()) {
    input.signal?.throwIfAborted();
    const bytes = await readFile(join(source, path));
    if (path.endsWith(".wasm") && bytes.length > splitAbove) {
      const sha256 = createHash("sha256").update(bytes).digest("hex"), packed = gzipSync(bytes, { level: 9 }), parts = [];
      for (let at = 0, index = 0; at < packed.length; at += partBytes, index++) {
        const slice = packed.subarray(at, at + partBytes), name = `semio-parts/${sha256.slice(0, 16)}-${index}.gzpart`;
        await put(name, slice);
        parts.push({ path: `/${name}`, bytes: slice.length });
      }
      split.push({ path: `/${path.split("/").map(encodeURIComponent).join("/")}`, type: "application/wasm", bytes: bytes.length, sha256, parts });
    } else if (path.endsWith(".html")) {
      pages.set(path, bytes.toString("utf8").replace(/[ \t]*<script\b([^>]*)\bsrc="([^"]+)"([^>]*)><\/script>\n?/gu, (tag, before: string, src: string, after: string) => {
        if (!/type="module"/u.test(before + after)) return tag;
        const entry = src.startsWith("/") ? src : `/${src.replace(/^\.\//u, "")}`;
        if (!entries.includes(entry)) entries.push(entry);
        return "";
      }));
    } else {
      await put(path, bytes);
      if (/\.m?js$/u.test(path)) scripts.push(path);
    }
    input.progress?.({ done: done + 1, total: paths.length, path });
  }
  if (!entries.length) fail("No module entry script in the distribution pages", "Kein Modul-Einstiegsskript in den Seiten");
  const manifest: StaticSiteManifest = { version: 1, files: split, entries };
  const routes = await script("🛰️routes/🚪️install/🟦️.ts", manifest);
  for (const path of scripts) await put(path, `${routes}\n${await readFile(join(out, path), "utf8")}`);
  await put("semio-boot.js", await script("🚀️boot/🚪️install/🟦️.ts", manifest));
  for (const [path, html] of pages) await put(path, html.replace(/<\/body>/iu, () => `<script src="/semio-boot.js"></script></body>`));
  await put("semio-site.json", `${JSON.stringify(manifest)}\n`);
  if (input.notices) {
    const { license, modules, packages } = input.notices;
    await put("LICENSE.md", await readFile(license));
    await put("NOTICE.txt", ["Third-party software and fonts in this website. The website itself is under the licence in LICENSE.md.\n", await staticSiteNotices(modules, packages), ...await Promise.all((input.notices.files ?? []).map(file => readFile(file, "utf8")))].join("\n"));
  }
  return manifest;
}
