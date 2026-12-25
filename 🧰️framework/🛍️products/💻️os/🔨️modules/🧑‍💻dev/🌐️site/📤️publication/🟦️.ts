/** 📤️ Writes a playground's static site into a folder that also holds other things, such as a Pages repository: everything is
 * planned and checked before the first write, and only files an earlier publication listed in its manifest are replaced or removed. */

import { createHash } from "node:crypto";
import { copyFile, link, lstat, mkdir, mkdtemp, readdir, readFile, rename, rm, rmdir, writeFile } from "node:fs/promises";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { gzipSync } from "node:zlib";
import { validateJsonSchemaSubset } from "@semio-tech/schema-validator-ts";
import { PACKED_SITE_POLICY_V1, packStaticSite } from "../../../🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🟦️.ts";
import { PACKAGE_ASSET_ROUTE, packageAssetUrl, readPackageAssetDeclarations } from "../../../../../../🔨️modules/🎠️kernel/📦️package-assets/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import { renderEditorPageV1, renderStartPageV1, SITE_ICON_PATH, sitePicturePath, type PlaygroundSiteV1 } from "../📄️pages/🟦️.ts";

export const SITE_MANIFEST = ".semio-site.json";
export type SiteFileV1 = Readonly<{ path: string; bytes: number }>;
/** 📦️ Brings a copy of a finished build output into its delivered form and answers every file it then holds, with sizes. */
export type SitePackingV1 = (folder: string, signal?: AbortSignal) => Promise<readonly SiteFileV1[]>;
export type SiteLimitsV1 = Readonly<{ maxFileBytes: number; maxTotalBytes: number }>;
export type SitePublicationReportV1 = Readonly<{ dryRun: boolean; files: readonly SiteFileV1[]; written: readonly string[]; unchanged: readonly string[]; removed: readonly string[]; totalBytes: number }>;
type ManifestEntry = { path: string; bytes: number; sha256: string };
type Planned = ManifestEntry & ({ source: string } | { content: Buffer });

const PROTECTED = new Set(["cname", "readme.md", ".git"]);
const REPLACED = new Set(["index.html", "404.html", "🌐️.html", ".nojekyll"]);

const isProtected = (path: string): boolean => PROTECTED.has(path.split("/")[0]!.toLowerCase());

function sitePath(path: unknown): string {
  if (typeof path !== "string" || !path || /[\\\u0000-\u001f]/u.test(path) || /^[A-Za-z]:/u.test(path) || path.split("/").some((part) => !part || part === "." || part === "..")) throw new Error(`Not a path inside the site: ${String(path)}`);
  return path;
}

export const SITE_PUBLISH_USAGE = "publish --build <folder> --contribution <file> --variants <a,b,…> --destination <folder> [--dry-run]";

/** ⌨️ The publication's arguments; a task runner may forward an option as two words or as `--name=value`. */
export function parseSitePublishArgsV1(args: readonly string[]): Readonly<{ build: string; contribution: string; variants: readonly string[]; destination: string; dryRun: boolean }> {
  const values = new Map<string, string>(), names = ["build", "contribution", "variants", "destination"];
  let dryRun = false;
  for (let index = 0; index < args.length; index++) {
    if (args[index] === "--") continue;
    const [, name, inline] = /^--([a-z-]+)(?:=([\s\S]*))?$/u.exec(args[index]!) ?? [];
    if (name === "dry-run" && (inline === undefined || inline === "true")) { dryRun = true; continue; }
    const value = inline ?? args[++index];
    if (!name || !names.includes(name) || !value) throw new Error(SITE_PUBLISH_USAGE);
    values.set(name, value);
  }
  const [build, contribution, variants, destination] = names.map((name) => values.get(name));
  if (!build || !contribution || !variants || !destination) throw new Error(SITE_PUBLISH_USAGE);
  return { build, contribution, variants: variants.split(","), destination, dryRun };
}

/** 📂️ Every regular file below a folder; a link could point outside it, so none is admitted. */
export const listBuildOutputV1: SitePackingV1 = async (buildOutput, signal) => {
  const files: SiteFileV1[] = [];
  const walk = async (folder: string): Promise<void> => {
    for (const entry of await readdir(join(buildOutput, folder), { withFileTypes: true })) {
      signal?.throwIfAborted();
      const path = folder ? `${folder}/${entry.name}` : entry.name;
      if (entry.isDirectory()) await walk(path);
      else if (entry.isFile()) files.push({ path, bytes: (await lstat(join(buildOutput, path))).size });
      else throw new Error(`Build output holds a link or special file: ${path}`);
    }
  };
  await walk("");
  return files.sort((left, right) => (left.path < right.path ? -1 : 1));
};

/** 🗜️ The delivered form of a build: component cores too large for the host become gzip parts. */
export const packSiteV1: SitePackingV1 = (folder, signal) => packStaticSite(folder, { signal });

/** ⚖️ What opening an editor the first time downloads, as a gzip-serving host sends it: the packed cores as they are, every
 * script, style and component file, and the largest engine, since an editor loads at most one. */
export async function firstDownloadBytesV1(folder: string, files: readonly SiteFileV1[], packedBytes: number): Promise<number> {
  let total = packedBytes, engine = 0;
  for (const { path } of files) {
    const component = path.startsWith("🔌️plugin-modules/") && /\.(?:wasm|json)$/u.test(path) && !path.endsWith("sources.json") && !/(?:transpile|receipt)\.json$/u.test(path);
    const script = /\.(?:js|mjs|css)$/u.test(path), wasm = path.startsWith("🧶️bundles/") && path.endsWith(".wasm");
    if (!component && !script && !wasm) continue;
    const bytes = gzipSync(await readFile(join(folder, path))).length;
    if (wasm) engine = Math.max(engine, bytes);
    else total += bytes;
  }
  return total + engine;
}

/** 🪞️ Mirrors a build output beside itself by hard links, so packing never touches what the build produced. */
async function stageBuild(buildOutput: string, signal?: AbortSignal): Promise<string> {
  const files = await listBuildOutputV1(buildOutput, signal);
  if (!files.some((file) => file.path === "index.html")) throw new Error(`No finished build in ${buildOutput}`);
  const stage = await mkdtemp(join(dirname(buildOutput), ".semio-site-"));
  try {
    for (const { path } of files) {
      signal?.throwIfAborted();
      await mkdir(dirname(join(stage, path)), { recursive: true });
      await link(join(buildOutput, path), join(stage, path)).catch(() => copyFile(join(buildOutput, path), join(stage, path)));
    }
  } catch (error) {
    await rm(stage, { recursive: true, force: true });
    throw error;
  }
  return stage;
}

/** 📦️ Adds every file asset the built plugins declare to the staged site at the address their pages fetch it from, with the declared bytes.
 * @see ../../../../../../🔨️modules/🎠️kernel/📦️package-assets/🟦️.ts */
async function stagePackageAssets(stage: string, root: string, signal?: AbortSignal): Promise<void> {
  for (const { path } of await listBuildOutputV1(stage)) {
    if (!/^🔌️plugin-modules\/[^/]+\/🔣️\.json$/u.test(path)) continue;
    for (const { name, sizeBytes, sha256 } of readPackageAssetDeclarations(JSON.parse(await readFile(join(stage, path), "utf8")))) {
      signal?.throwIfAborted();
      if (packageAssetUrl(name, "https://site.invalid/") === undefined) continue;
      const bytes = await existing(resolve(root), sitePath(name));
      if (!bytes) throw new Error(`Missing package asset ${name}, declared by ${path}`);
      if (bytes.length !== sizeBytes || hash(bytes) !== sha256) throw new Error(`Package asset ${name} differs from its declaration in ${path}`);
      const target = join(stage, PACKAGE_ASSET_ROUTE.slice(1), name);
      await rm(target, { force: true });
      await mkdir(dirname(target), { recursive: true });
      await writeFile(target, bytes);
    }
  }
}

function hash(bytes: Buffer): string {
  return createHash("sha256").update(bytes).digest("hex");
}

async function existing(root: string, path: string): Promise<Buffer | undefined> {
  let current = root;
  const parts = path.split("/");
  for (const [index, part] of parts.entries()) {
    current = join(current, part);
    let stat;
    try { stat = await lstat(current); } catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") return undefined; throw error; }
    if (stat.isSymbolicLink() || (index === parts.length - 1 ? !stat.isFile() : !stat.isDirectory())) throw new Error(`Destination holds something else at: ${path}`);
  }
  return readFile(current);
}

const contains = (folder: string, other: string): boolean => {
  const tail = relative(folder, other);
  return tail !== ".." && !tail.startsWith(".." + sep) && !isAbsolute(tail);
};

async function readManifest(destination: string): Promise<ManifestEntry[]> {
  const bytes = await existing(destination, SITE_MANIFEST);
  if (!bytes) return [];
  const manifest = JSON.parse(bytes.toString("utf8")) as { files: ManifestEntry[] };
  if (validateJsonSchemaSubset({ ...schema.$defs.SiteManifestV1, $defs: schema.$defs }, manifest).length) throw new Error(`Invalid ${SITE_MANIFEST} in the destination`);
  for (const entry of manifest.files) if (isProtected(sitePath(entry.path))) throw new Error(`Manifest lists a protected file: ${entry.path}`);
  return manifest.files;
}

/** 🔗️ Refuses a page that refers to anything but a file of the site itself. */
function checkReferences(page: string, html: string, files: ReadonlySet<string>): void {
  const markup = html.replace(/(<(script|style)\b[^>]*>)[\s\S]*?(<\/\2>)/gu, "$1$3");
  for (const [, , double, single] of markup.matchAll(/<[a-z][^>]*?\s(href|src)\s*=\s*(?:"([^"]*)"|'([^']*)')/giu)) {
    const reference = double ?? single!;
    if (reference.startsWith("data:") || reference.startsWith("#")) continue;
    if (!reference.startsWith("/") || reference.startsWith("//")) throw new Error(`${page} refers outside the site: ${reference}`);
    let path = decodeURIComponent(reference.split(/[?#]/u)[0]!).slice(1);
    if (path === "" || path.endsWith("/")) path += "index.html";
    if (!files.has(path)) throw new Error(`${page} refers to a file the site does not hold: ${reference}`);
  }
}

async function writeAtomic(path: string, write: (temporary: string) => Promise<void>): Promise<void> {
  await mkdir(dirname(path), { recursive: true });
  const temporary = `${path}.semio-part`;
  try {
    await write(temporary);
    await rename(temporary, path);
  } finally { await rm(temporary, { force: true }); }
}

const manifestText = (files: readonly ManifestEntry[]): string =>
  JSON.stringify({ version: 1, files: [...files].sort((left, right) => (left.path < right.path ? -1 : 1)).map(({ path, bytes, sha256 }) => ({ path, bytes, sha256 })) }, null, 1) + "\n";

type SiteRequestV1 = Readonly<{ buildOutput: string; siteRoot: string; site: PlaygroundSiteV1; destination: string; assetRoot?: string; dryRun?: boolean; pack?: SitePackingV1; limits?: SiteLimitsV1; signal?: AbortSignal; progress?: (path: string, completed: number, total: number) => void }>;

export async function publishSiteV1(request: SiteRequestV1): Promise<SitePublicationReportV1> {
  const { site, signal } = request;
  const limits = request.limits ?? schema["x-semio-host-limits"];
  if (validateJsonSchemaSubset(schema, site).length) throw new Error("Invalid site declaration");
  if (new Set(site.editors.map((editor) => editor.variant)).size !== site.editors.length) throw new Error("A site declares each editor once");
  const buildOutput = resolve(request.buildOutput), destination = resolve(request.destination);
  if (contains(buildOutput, destination) || contains(destination, buildOutput)) throw new Error("The destination and the build output must not contain each other");
  const stage = await stageBuild(buildOutput, signal);
  try {
    if (request.assetRoot !== undefined) await stagePackageAssets(stage, request.assetRoot, signal);
    const built = await (request.pack ?? packSiteV1)(stage, signal);
    return await writeSite(request, limits, stage, built, destination);
  } finally { await rm(stage, { recursive: true, force: true }); }
}

async function writeSite(request: SiteRequestV1, limits: SiteLimitsV1, stage: string, built: readonly SiteFileV1[], destination: string): Promise<SitePublicationReportV1> {
  const { site, signal } = request;
  const planned = new Map<string, Planned>();
  const add = (entry: Planned): void => {
    if (planned.has(entry.path)) throw new Error(`Two files claim the site path: ${entry.path}`);
    planned.set(entry.path, entry);
  };
  const generated = async (path: string, content: Buffer): Promise<void> => add({ path, content, bytes: content.length, sha256: hash(content) });
  for (const file of built) {
    signal?.throwIfAborted();
    const path = sitePath(file.path);
    if (isProtected(path) || REPLACED.has(path) || path === SITE_MANIFEST) continue;
    const source = join(stage, path), bytes = await readFile(source);
    add({ path, source, bytes: bytes.length, sha256: hash(bytes) });
  }
  const fontPath = built.map((file) => file.path).find((path) => /anta/iu.test(path) && /latin(?!-ext)/iu.test(path) && path.endsWith(".woff2"));
  const shell = await readFile(join(stage, "index.html"), "utf8");
  const picture = async (path: string, name: string): Promise<void> => {
    const bytes = await existing(resolve(request.siteRoot), sitePath(name));
    if (!bytes) throw new Error(`Missing site picture: ${name}`);
    await generated(path, bytes);
  };
  const packed = built.some((file) => file.path === PACKED_SITE_POLICY_V1.manifestFile) ? (JSON.parse(await readFile(join(stage, PACKED_SITE_POLICY_V1.manifestFile), "utf8")) as { files: { encodedBytes: number }[] }).files : [];
  const packedBytes = packed.reduce((sum, file) => sum + file.encodedBytes, 0);
  const page = { fontPath, firstOpeningBytes: await firstDownloadBytesV1(stage, built, packedBytes) };
  await generated(".nojekyll", Buffer.alloc(0));
  const only = site.editors.length === 1 ? site.editors[0]! : undefined;
  await generated("index.html", Buffer.from(only ? renderEditorPageV1(shell, site, only.variant, page) : renderStartPageV1(site, page)));
  await generated("404.html", Buffer.from(renderStartPageV1(site, { ...page, notFound: true })));
  await picture(SITE_ICON_PATH, site.icon);
  for (const editor of site.editors) {
    if (!only) await generated(`${editor.variant}/index.html`, Buffer.from(renderEditorPageV1(shell, site, editor.variant, page)));
    await picture(sitePicturePath(editor.variant), editor.picture);
  }

  const files = [...planned.values()].sort((left, right) => (left.path < right.path ? -1 : 1));
  const oversized = files.filter((file) => file.bytes > limits.maxFileBytes);
  if (oversized.length) throw new Error(`Files over ${limits.maxFileBytes} bytes: ${oversized.map((file) => `${file.path} (${file.bytes})`).join(", ")}`);
  const totalBytes = files.reduce((sum, file) => sum + file.bytes, 0), budget = Math.min(site.budgetBytes, limits.maxTotalBytes);
  if (totalBytes > budget) throw new Error(`The site takes ${totalBytes} bytes, over its budget of ${budget}`);
  const paths = new Set(planned.keys());
  for (const file of files) if ("content" in file && file.path.endsWith(".html")) checkReferences(file.path, file.content.toString("utf8"), paths);

  const before = await readManifest(destination), owned = new Set(before.map((entry) => entry.path));
  const written: string[] = [], unchanged: string[] = [], removed: string[] = [];
  for (const file of files) {
    signal?.throwIfAborted();
    const present = await existing(destination, file.path);
    if (present && (hash(present)) === file.sha256) unchanged.push(file.path);
    else if (present && !owned.has(file.path)) throw new Error(`Refusing to replace a file no publication wrote: ${file.path}`);
    else written.push(file.path);
  }
  for (const entry of before) if (!planned.has(entry.path) && (await existing(destination, entry.path))) removed.push(entry.path);
  const report: SitePublicationReportV1 = { dryRun: request.dryRun === true, files: files.map(({ path, bytes }) => ({ path, bytes })), written, unchanged, removed, totalBytes };
  if (request.dryRun) return report;

  signal?.throwIfAborted();
  await mkdir(destination, { recursive: true });
  const manifest = async (entries: readonly ManifestEntry[]): Promise<void> => writeAtomic(join(destination, SITE_MANIFEST), (temporary) => writeFile(temporary, manifestText(entries)));
  await manifest([...new Map([...before, ...files].map((entry) => [entry.path, entry])).values()]);
  let completed = 0;
  for (const path of written) {
    signal?.throwIfAborted();
    const file = planned.get(path)!;
    await writeAtomic(join(destination, path), (temporary) => ("source" in file ? copyFile(file.source, temporary) : writeFile(temporary, file.content)));
    request.progress?.(path, ++completed, written.length);
  }
  for (const path of removed) {
    signal?.throwIfAborted();
    await rm(join(destination, path));
    for (let folder = dirname(path); folder !== "."; folder = dirname(folder)) {
      try { await rmdir(join(destination, folder)); } catch { break; }
    }
  }
  await manifest(files);
  return report;
}
