import { STATIC_SITE_PART_BYTES, staticSitePartSizeV1 } from "../📐️policy/🟦️.ts";
/** 📦️ Turns a finished single-app distribution into static-host files: large programs split into compressed parts, the local routes prepended to every script and the boot screen in front of the application. */
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { lstat, mkdir, readdir, readFile, writeFile } from "node:fs/promises";
import { dirname, join, resolve, sep } from "node:path";
import { pipeline } from "node:stream/promises";
import { createGzip } from "node:zlib";
import { isCompressedBrowserCore } from "../../../../🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️cores/🟦️.ts";
import { PACKED_SITE_POLICY_V1 } from "../../../../🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🟦️.ts";
import type { StaticSiteManifest, StaticSiteSplitFile } from "../🛰️routes/🟦️.ts";
import { versionPackedStaticSiteV1, type StaticSiteReleasePaths } from "./🏷️release/🟦️.ts";
import { admitStaticSiteArtifactSourceV1 } from "./📥️source/🟦️.ts";

export type StaticSiteNotices = Readonly<{ license: string; modules: string; packages: readonly string[]; files?: readonly string[] }>;
export type StaticSitePackInput = Readonly<{
  source: string;
  sourceArtifactOwner?: string;
  out: string;
  splitAboveBytes?: number;
  partBytes?: number;
  notices?: StaticSiteNotices;
  documentStorage?: StaticSiteManifest["documentStorage"];
  startupRoots?: readonly string[];
  onDemandRoots?: readonly string[];
  versioned?: StaticSiteReleasePaths;
  signal?: AbortSignal;
  progress?: (row: Readonly<{ done: number; total: number; path: string }>) => void;
}>;

const PART_BYTES = STATIC_SITE_PART_BYTES;
const PACK_ORIGIN = "https://static-site.invalid";
const fail = (en: string, de: string): never => { throw new Error(`${en} / ${de}`); };
const assetPath = (path: string): string => "/" + path.split("/").map(encodeURIComponent).join("/");

/** 🧭️ Resolves an authored module URL against its own page and admits only bundled scripts. */
function bundledEntry(src: string, page: string, modules: ReadonlySet<string>): string {
  const missing = () => fail(`Missing local module entry in ${page}: ${src}`, `Lokaler Moduleinstieg fehlt in ${page}: ${src}`);
  let url: URL, path: string;
  try {
    url = new URL(src, PACK_ORIGIN + assetPath(page));
    path = decodeURIComponent(url.pathname.slice(1));
  } catch {
    return missing();
  }
  if (url.origin !== PACK_ORIGIN || !modules.has(path)) return missing();
  return assetPath(path) + url.search + url.hash;
}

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

/** 🧵️ Splits a core using bounded buffering and preserves existing gzip assets byte for byte. */
async function splitCore(path: string, source: string, partBytes: number, encoded: boolean, load: StaticSiteSplitFile["load"], put: (path: string, bytes: Uint8Array) => Promise<void>, signal?: AbortSignal): Promise<StaticSiteSplitFile> {
  const hash = createHash("sha256"), parts: StaticSiteSplitFile["parts"][number][] = [];
  let bytes = 0;
  const count = async function* (chunks: AsyncIterable<Buffer>) {
    for await (const chunk of chunks) {
      hash.update(chunk);
      bytes += chunk.length;
      yield chunk;
    }
  };
  const write = async (chunks: AsyncIterable<Buffer>) => {
    const buffer = Buffer.allocUnsafe(partBytes);
    let filled = 0;
    const flush = async () => {
      signal?.throwIfAborted();
      const part = buffer.subarray(0, filled);
      const digest = createHash("sha256").update(part).digest("hex");
      const name = `semio-parts/${digest}.gzpart`;
      await put(name, part);
      parts.push({ path: `/${name}`, bytes: filled });
      filled = 0;
    };
    for await (const chunk of chunks) {
      let offset = 0;
      while (offset < chunk.length) {
        const copied = chunk.copy(buffer, filled, offset, offset + partBytes - filled);
        offset += copied;
        filled += copied;
        if (filled === partBytes) await flush();
      }
    }
    if (filled) await flush();
  };
  const stream = createReadStream(source);
  if (encoded) await pipeline(stream, count, write, { signal });
  else await pipeline(stream, count, createGzip({ level: 9 }), write, { signal });
  return {
    path: assetPath(path),
    load,
    type: encoded ? "application/octet-stream" : "application/wasm",
    ...(encoded ? { encoding: "identity" as const } : {}),
    bytes,
    sha256: hash.digest("hex"),
    parts,
  };
}

/** 📦️ Writes the packed site into a folder that does not exist yet and returns its manifest.
 * @see ../🛰️routes/🟦️.ts */
export async function packStaticSite(input: StaticSitePackInput): Promise<StaticSiteManifest> {
  const source = resolve(input.source), out = resolve(input.out), partBytes = input.partBytes ?? PART_BYTES, splitAbove = input.splitAboveBytes ?? PART_BYTES;
  if (out === source || out.startsWith(source + sep) || source.startsWith(out + sep)) fail("Source and output must be separate folders", "Quelle und Ausgabe müssen getrennte Ordner sein");
  if (!staticSitePartSizeV1(partBytes) || !Number.isSafeInteger(splitAbove) || splitAbove < 1) fail("Invalid static site split size", "Ungültige Teilgröße der statischen Seite");
  if (await lstat(out).then(() => true, () => false)) fail(`Output folder exists already: ${out}`, `Ausgabeordner existiert bereits: ${out}`);
  const artifact = input.sourceArtifactOwner === undefined ? undefined
    : await admitStaticSiteArtifactSourceV1(source, input.sourceArtifactOwner, input.signal ?? new AbortController().signal);
  const paths = artifact?.paths ?? await files(source);
  for (const root of [...(input.startupRoots ?? []), ...(input.onDemandRoots ?? [])]) {
    if (!root || root.startsWith("/") || /[\\:\u0000-\u001f]/u.test(root) || root.split("/").some(part => !part || part === "." || part === "..") || !paths.some(path => path.startsWith(root + "/") && (path.endsWith(".wasm") || isCompressedBrowserCore(path)))) fail(`Invalid or missing program core root: ${root}`, `Ungültiger oder fehlender Programmordner: ${root}`);
  }
  if ((input.startupRoots ?? []).some(first => (input.onDemandRoots ?? []).some(second => first === second || first.startsWith(second + "/") || second.startsWith(first + "/")))) fail("Startup and on-demand roots overlap", "Start- und On-Demand-Ordner überschneiden sich");
  if (!paths.includes("index.html")) fail("The build has no index.html", "Dem Build fehlt index.html");
  if (paths.some(path => path.startsWith("semio-"))) fail("The build is packed already", "Der Build ist bereits gepackt");
  const split: StaticSiteSplitFile[] = [], scripts = new Set(paths.filter(path => /\.m?js$/u.test(path))), entries = new Set<string>(), pages = new Map<string, string>();
  for (const path of paths.filter(path => path.endsWith(".html"))) {
    input.signal?.throwIfAborted();
    const markup = await readFile(join(source, path), "utf8");
    pages.set(path, markup.replace(/[ \t]*<script\b([^>]*)\ssrc="([^"]*)"([^>]*)><\/script>\n?/gu, (tag, before: string, src: string, after: string) => {
      if (!/(?:^|\s)type="module"(?:\s|$)/u.test(before + " " + after)) return tag;
      entries.add(bundledEntry(src, path, scripts));
      return "";
    }));
  }
  if (!entries.size) fail("No module entry script in the distribution pages", "Kein Modul-Einstiegsskript in den Seiten");
  const put = async (path: string, content: string | Uint8Array): Promise<void> => { await mkdir(dirname(join(out, path)), { recursive: true }); await writeFile(join(out, path), content); };
  const releaseHash = createHash("sha256");
  for (const [done, path] of paths.entries()) {
    input.signal?.throwIfAborted();
    releaseHash.update(path).update("\0");
    if (pages.has(path)) releaseHash.update(createHash("sha256").update(pages.get(path)!).digest("hex"));
    else {
      const file = join(source, path), encoded = isCompressedBrowserCore(path);
      const onDemand = input.onDemandRoots?.some(root => path.startsWith(root + "/"));
      if ((path.endsWith(".wasm") || encoded) && (onDemand || (await lstat(file)).size > splitAbove)) {
        const row = await splitCore(path, file, partBytes, encoded, onDemand ? "on-demand" : "startup", put, input.signal);
        split.push(row);
        releaseHash.update(row.sha256);
      } else {
        const content = await readFile(file);releaseHash.update(createHash("sha256").update(content).digest("hex"));await put(path, content);
      }
    }
    input.progress?.({ done: done + 1, total: paths.length, path });
  }
  const manifest: StaticSiteManifest = { version: 1, files: split, entries: [...entries], ...(input.documentStorage ? { documentStorage: input.documentStorage } : {}) };
  releaseHash.update(JSON.stringify(manifest));
  const worker = await Bun.build({ entrypoints: [join(import.meta.dir, "../../../../🔌️plugin/📇️registry/🌎️hub-source/👷️service-worker/🟦️.ts")], format: "esm", target: "browser", minify: true });
  if (!worker.success) fail(`Cannot build the update worker: ${worker.logs.join("; ")}`, "Der Update-Worker lässt sich nicht bauen");
  await put("semio-update-worker.js", `${await worker.outputs[0]!.text()}\n/* release ${releaseHash.digest("hex")} */\n`);
  const routes = await script("🛰️routes/🚪️install/🟦️.ts", manifest);
  for (const path of scripts) await put(path, `${routes}\n${await readFile(join(out, path), "utf8")}`);
  await put("semio-boot.js", await script("🚀️boot/🚪️install/🟦️.ts", manifest));
  for (const [path, html] of pages) await put(path, html.replace(/<\/body>/iu, () => `<script src="/semio-boot.js"></script></body>`));
  await put("semio-site.json", `${JSON.stringify(manifest)}\n`);
  /** 🗜️ A static site splits its own cores, so an empty packed manifest answers the module loader's probe instead of a 404. */
  await put(PACKED_SITE_POLICY_V1.manifestFile, `${JSON.stringify({ schema: PACKED_SITE_POLICY_V1.manifestSchema, files: [] })}\n`);
  if (input.notices) {
    const { license, modules, packages } = input.notices;
    await put("LICENSE.md", await readFile(license));
    await put("NOTICE.txt", ["Third-party software and fonts in this website. The website itself is under the licence in LICENSE.md.\n", await staticSiteNotices(modules, packages), ...await Promise.all((input.notices.files ?? []).map(file => readFile(file, "utf8")))].join("\n"));
  }
  await artifact?.recheck();
  return input.versioned ? versionPackedStaticSiteV1(out, await files(out), input.versioned, input.signal) : manifest;
}
