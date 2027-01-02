/** 📤️ Writes a playground's static site into a folder that also holds other things, such as a Pages repository: everything is
 * planned and checked before the first write, and only files an earlier publication listed in its manifest are replaced or removed. */

import { createHash } from "node:crypto";
import { constants, createReadStream } from "node:fs";
import { copyFile, lstat, mkdir, mkdtemp, readdir, readFile, realpath, rm, writeFile } from "node:fs/promises";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { Readable, Writable } from "node:stream";
import { pipeline } from "node:stream/promises";
import { createGzip } from "node:zlib";
import { validateJsonSchemaSubset } from "@semio-tech/schema-validator-ts";
import { foldNameV1 } from "@semio-tech/framework-filesystem/paths/fold";
import { PACKED_SITE_POLICY_V1, packStaticSite } from "../../../🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🟦️.ts";
import { parseIoEntryDescriptors } from "../../../../../../🔨️modules/🚪️io/🧬️schema/📦️packages/🟦️typescript/🟦️.ts";
import { MODULE_EXTENSION_ROUTE, MODULE_PLUGIN_ROUTE } from "../../../🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import { DescriptorTextLimitError, PLUGIN_DESCRIPTOR_TEXT_POLICY, readDescriptorText } from "../../../../../../🔨️modules/🎠️kernel/📇️descriptor/📥️text/🟦️.ts";
import { PACKAGE_ASSET_ROUTE, packageAssetUrl, readPackageAssetDeclarations } from "../../../../../../🔨️modules/🎠️kernel/📦️package-assets/🟦️.ts";
import { assertStaticSiteInstallationPathsV1, assertStaticSitePathsV1, canonicalStaticSiteTargetV1, installPreparedStaticSiteV1, prepareStaticSiteInstallationV1, recoverStaticSite, withStaticSitePublicationLockV1 } from "../../🚚️distribution/🌐️static-site/📤️installation/🟦️.ts";
import { packStaticSite as packLocalStaticSite } from "../../🚚️distribution/🌐️static-site/📦️pack/🟦️.ts";
import { admitStaticSiteArtifactSourceV1 } from "../../🚚️distribution/🌐️static-site/📦️pack/📥️source/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import { renderEditorPageV1, renderStartPageV1, SITE_ICON_PATH, sitePicturePath, type PlaygroundSiteV1 } from "../📄️pages/🟦️.ts";

export const SITE_MANIFEST = ".semio-site.json";
export type SiteFileV1 = Readonly<{ path: string; bytes: number }>;
/** 📦️ Brings a copy of a finished build output into its delivered form and answers every file it then holds, with sizes. */
export type SitePackingV1 = (folder: string, signal?: AbortSignal) => Promise<readonly SiteFileV1[]>;
export type SiteLimitsV1 = Readonly<{ maxFileBytes: number; maxTotalBytes: number }>;
export type SitePublicationReportV1 = Readonly<{ dryRun: boolean; release?: string; files: readonly SiteFileV1[]; written: readonly string[]; unchanged: readonly string[]; removed: readonly string[]; totalBytes: number }>;
type ManifestEntry = { path: string; bytes: number; sha256: string };
type SiteReceipt = Readonly<{ files: readonly ManifestEntry[]; assetReleases?: readonly string[]; deployedRelease?: string }>;
type Planned = ManifestEntry & ({ source: string } | { content: Buffer });

const PROTECTED = new Set(["cname", "readme.md", ".git"]);
const REPLACED = new Set(["index.html", "404.html", "🌐️.html", ".nojekyll"]);
const MODULE_ROUTES = new Set([MODULE_PLUGIN_ROUTE, MODULE_EXTENSION_ROUTE].map((route) => route.slice(1)));

const isProtected = (path: string): boolean => PROTECTED.has(path.split("/")[0]!.toLowerCase());

function sitePath(path: unknown): string {
  if (typeof path !== "string" || !path || /[\\\u0000-\u001f]/u.test(path) || /^[A-Za-z]:/u.test(path) || path.split("/").some((part) => !part || part === "." || part === "..")) throw new Error(`Not a path inside the site: ${String(path)}`);
  return path;
}

export const SITE_PUBLISH_USAGE = "publish --build <folder> --contribution <file> --variants <a,b,…> --destination <folder> [--dry-run] [--require-exact-receipt] [--deployed-release <id>]";

/** ⌨️ The publication's arguments; a task runner may forward an option as two words or as `--name=value`. */
export function parseSitePublishArgsV1(args: readonly string[]): Readonly<{ build: string; contribution: string; variants: readonly string[]; destination: string; dryRun: boolean; requireExactReceipt?: boolean; deployedRelease?: string }> {
  const values = new Map<string, string>(), names = ["build", "contribution", "variants", "destination", "deployed-release"];
  let dryRun = false, requireExactReceipt = false;
  for (let index = 0; index < args.length; index++) {
    if (args[index] === "--") continue;
    const [, name, inline] = /^--([a-z-]+)(?:=([\s\S]*))?$/u.exec(args[index]!) ?? [];
    if (name === "dry-run" && (inline === undefined || inline === "true")) { dryRun = true; continue; }
    if (name === "require-exact-receipt" && !requireExactReceipt && (inline === undefined || inline === "true")) { requireExactReceipt = true; continue; }
    const value = inline ?? args[++index];
    if (!name || !names.includes(name) || !value) throw new Error(SITE_PUBLISH_USAGE);
    values.set(name, value);
  }
  const [build, contribution, variants, destination, deployedRelease] = names.map((name) => values.get(name));
  if (!build || !contribution || !variants || !destination) throw new Error(SITE_PUBLISH_USAGE);
  if (deployedRelease !== undefined && !/^[0-9a-f]{12}$/u.test(deployedRelease)) throw new Error(SITE_PUBLISH_USAGE);
  return { build, contribution, variants: variants.split(","), destination, dryRun, ...(deployedRelease ? { deployedRelease } : {}) };
}

/** 📂️ Every regular file below a folder; a link could point outside it, so none is admitted. */
export const SITE_PROMOTE_USAGE = "promote --candidate <folder> --receipt-sha256 <sha256> --destination <folder> [--dry-run] [--require-exact-receipt] [--deployed-release <id>] [--expected-destination-receipt <absent|sha256>] [--previous-manifest-sha256 <sha256>] [--adopt <path>=<sha256>]...";

/** ⌨️ The immutable candidate and the pinned receipt to promote. */
export function parseSitePromoteArgsV1(args: readonly string[]): Readonly<{ candidate: string; receiptSha256: string; destination: string; dryRun: boolean; requireExactReceipt?: boolean; deployedRelease?: string; expectedDestinationReceipt?: string; previousManifestSha256?: string; adopt?: readonly SiteAdoptionV1[] }> {
  const values = new Map<string, string>(), adopt: SiteAdoptionV1[] = [];
  let dryRun = false, requireExactReceipt = false;
  for (let index = 0; index < args.length; index++) {
    if (args[index] === "--") continue;
    const [, name, inline] = /^--([a-z0-9-]+)(?:=([\s\S]*))?$/u.exec(args[index]!) ?? [];
    if (name === "dry-run" && (inline === undefined || inline === "true")) { dryRun = true; continue; }
    if (name === "require-exact-receipt" && !requireExactReceipt && (inline === undefined || inline === "true")) { requireExactReceipt = true; continue; }
    const value = inline ?? args[++index];
    if (name === "adopt" && value) {
      const match = /^(.+)=([0-9a-f]{64})$/u.exec(value);
      if (!match) throw new Error(SITE_PROMOTE_USAGE);
      adopt.push({ path: match[1]!, sha256: match[2]! });
      continue;
    }
    if (!name || !["candidate", "receipt-sha256", "destination", "deployed-release", "expected-destination-receipt", "previous-manifest-sha256"].includes(name) || !value || values.has(name)) throw new Error(SITE_PROMOTE_USAGE);
    values.set(name, value);
  }
  const candidate = values.get("candidate"), receiptSha256 = values.get("receipt-sha256"), destination = values.get("destination"), deployedRelease = values.get("deployed-release"), expectedDestinationReceipt = values.get("expected-destination-receipt");
  const previousManifestSha256 = values.get("previous-manifest-sha256");
  const request = { candidate, receiptSha256, destination, dryRun, ...(requireExactReceipt ? { requireExactReceipt } : {}), ...(expectedDestinationReceipt ? { expectedDestinationReceipt } : {}), ...(previousManifestSha256 ? { previousManifestSha256 } : {}), ...(deployedRelease ? { deployedRelease } : {}), ...(adopt.length ? { adopt } : {}) };
  if (validateJsonSchemaSubset({ ...schema.$defs.SitePromotionV1, $defs: schema.$defs }, request).length || !candidate || !receiptSha256 || !destination) throw new Error(SITE_PROMOTE_USAGE);
  validateAdoptions(adopt);
  return { candidate, receiptSha256, destination, dryRun, ...(requireExactReceipt ? { requireExactReceipt } : {}), ...(expectedDestinationReceipt ? { expectedDestinationReceipt } : {}), ...(previousManifestSha256 ? { previousManifestSha256 } : {}), ...(deployedRelease ? { deployedRelease } : {}), ...(adopt.length ? { adopt } : {}) };
}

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
export async function firstDownloadBytesV1(folder: string, files: readonly SiteFileV1[], packedBytes: number, signal?: AbortSignal): Promise<number> {
  signal?.throwIfAborted();
  let total = packedBytes, engine = 0;
  for (const { path } of files) {
    signal?.throwIfAborted();
    const component = path.startsWith("🔌️plugin-modules/") && /\.(?:wasm|json)$/u.test(path) && !path.endsWith("sources.json") && !/(?:transpile|receipt)\.json$/u.test(path);
    const script = /\.(?:js|mjs|css)$/u.test(path), wasm = path.startsWith("🧶️bundles/") && path.endsWith(".wasm");
    if (!component && !script && !wasm) continue;
    let bytes = 0;
    const counter = new Writable({ write(chunk: Buffer, _encoding, done) { bytes += chunk.length; done(); } });
    await pipeline(createReadStream(join(folder, path)), createGzip(), counter, { signal });
    if (wasm) engine = Math.max(engine, bytes);
    else total += bytes;
  }
  return total + engine;
}

/** 🪞️ Stages independent files beside the build, cloning their blocks where the filesystem supports it. */
async function stageBuild(buildOutput: string, signal?: AbortSignal, retained?: Readonly<{files: readonly string[]; owner: string; stagingRoot: string}>): Promise<string> {
  if (retained && !isAbsolute(retained.stagingRoot)) throw new Error("Absolute staging root required");
  const stagingRoot = retained ? await realpath(retained.stagingRoot) : dirname(buildOutput);
  if (retained && (contains(buildOutput, stagingRoot) || contains(stagingRoot, buildOutput))) throw new Error("Build output and staging root must be separate");
  const artifact = retained ? await admitStaticSiteArtifactSourceV1(buildOutput, retained.owner, signal ?? new AbortController().signal) : undefined;
  if (artifact && JSON.stringify([...artifact.paths].sort()) !== JSON.stringify([...retained!.files].sort())) throw new Error("Retained artifact roster differs");
  const files = (await listBuildOutputV1(buildOutput, signal)).filter(file => file.path !== ".semio-artifact.json");
  assertStaticSitePathsV1(buildOutput, files.map(file => file.path));
  if (!files.some((file) => file.path === "index.html")) throw new Error(`No finished build in ${buildOutput}`);
  const stage = await mkdtemp(join(stagingRoot, ".semio-site-"));
  try {
    assertStaticSitePathsV1(stage, files.map(file => file.path));
    for (const { path } of files) {
      signal?.throwIfAborted();
      await mkdir(dirname(join(stage, path)), { recursive: true });
      await copyFile(join(buildOutput, path), join(stage, path), constants.COPYFILE_FICLONE);
      if (artifact) artifact.verify(path, (await fingerprint(join(stage, path), signal)).sha256);
    }
    await artifact?.recheck();
  } catch (error) {
    await rm(stage, { recursive: true, force: true });
    throw error;
  }
  return stage;
}

/** 📦️ Adds every file asset the built plugins declare to the staged site at the address their pages fetch it from, with the declared bytes.
 * @see ../../../../../../🔨️modules/🎠️kernel/📦️package-assets/🟦️.ts */
async function stagePackageAssets(stage: string, root: string, signal?: AbortSignal): Promise<void> {
  for (const { path } of await listBuildOutputV1(stage, signal)) {
    if (!/^🔌️plugin-modules\/[^/]+\/🔣️\.json$/u.test(path)) continue;
    for (const { name, sizeBytes, sha256 } of readPackageAssetDeclarations(JSON.parse(await readFile(join(stage, path), "utf8")))) {
      signal?.throwIfAborted();
      if (packageAssetUrl(name, "https://site.invalid/") === undefined) continue;
      const bytes = await existing(resolve(root), sitePath(name));
      if (!bytes) throw new Error(`Missing package asset ${name}, declared by ${path}`);
      if (bytes.length !== sizeBytes || hash(bytes) !== sha256) throw new Error(`Package asset ${name} differs from its declaration in ${path}`);
      const assetPath = join(PACKAGE_ASSET_ROUTE.slice(1), name);
      assertStaticSitePathsV1(stage, [assetPath]);
      const target = join(stage, assetPath);
      await rm(target, { force: true });
      await mkdir(dirname(target), { recursive: true });
      await writeFile(target, bytes);
    }
  }
}

/** 🩺️ Checks the IO contributions the browser will read before their bytes can be installed. */
async function verifyBrowserIoContributions(stage: string, files: readonly SiteFileV1[], signal?: AbortSignal): Promise<void> {
  for (const { path } of files) {
    const parts = path.split("/");
    if (parts.length !== 3 || !MODULE_ROUTES.has(parts[0]!) || parts[2] !== "🔣️.json") continue;
    try {
      signal?.throwIfAborted();
      const stream = Readable.toWeb(createReadStream(join(stage, path), { signal })) as unknown as ReadableStream<Uint8Array>;
      const source = await readDescriptorText(new Response(stream), () => {}, PLUGIN_DESCRIPTOR_TEXT_POLICY, signal);
      const descriptor = JSON.parse(source) as { readonly contributions?: { readonly ioEntries?: unknown } };
      parseIoEntryDescriptors(descriptor.contributions?.ioEntries);
    } catch (error) {
      signal?.throwIfAborted();
      if (error instanceof DescriptorTextLimitError) throw new Error(`${path}: ${error.message}`, { cause: error });
      throw new Error(`${path}: malformed IO entry declaration. ${error instanceof Error ? error.message : String(error)}`, { cause: error });
    }
  }
}

function hash(bytes: Buffer): string {
  return createHash("sha256").update(bytes).digest("hex");
}

/** 🔍️ Resolves an existing regular file without following a link within the destination. */
type SiteStatV1 = Readonly<{ isSymbolicLink(): boolean; isFile(): boolean; isDirectory(): boolean }>;
export type SiteStatReaderV1 = (path: string) => Promise<SiteStatV1>;

async function existingFile(root: string, path: string, statFile: SiteStatReaderV1 = lstat): Promise<string | undefined> {
  let current = root;
  const parts = path.split("/");
  for (const [index, part] of parts.entries()) {
    current = join(current, part);
    let stat;
    try { stat = await statFile(current); } catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") return undefined; throw error; }
    if (stat.isSymbolicLink() || (index === parts.length - 1 ? !stat.isFile() : !stat.isDirectory())) throw new Error(`Destination holds something else at: ${path}`);
  }
  return current;
}

async function existing(root: string, path: string): Promise<Buffer | undefined> {
  const file = await existingFile(root, path);
  return file === undefined ? undefined : readFile(file);
}

/** 🧾️ Reads a file's size and digest with a bounded buffer. */
async function fingerprint(file: string, signal?: AbortSignal): Promise<Pick<ManifestEntry, "bytes" | "sha256">> {
  const digest = createHash("sha256");
  let bytes = 0;
  for await (const chunk of createReadStream(file, { signal })) {
    digest.update(chunk);
    bytes += chunk.length;
  }
  return { bytes, sha256: digest.digest("hex") };
}

const contains = (folder: string, other: string): boolean => {
  const tail = relative(folder, other);
  return tail !== ".." && !tail.startsWith(".." + sep) && !isAbsolute(tail);
};

async function readManifest(destination: string): Promise<SiteReceipt> {
  const bytes = await existing(destination, SITE_MANIFEST);
  if (!bytes) return { files: [] };
  return parseManifest(bytes);
}

/** 🗂️ Refuses portable path aliases before creating a snapshot or installation. */
function assertPortableSiteRosterV1(files: readonly Pick<ManifestEntry, "path">[]): void {
  const claimed = new Map<string, { path: string; file: boolean }>();
  for (const path of [...PROTECTED, SITE_MANIFEST]) claimed.set(foldNameV1(path), { path, file: true });
  for (const { path } of files) {
    const parts = path.split("/");
    let prefix = "";
    for (const [index, part] of parts.entries()) {
      prefix = index === 0 ? part : prefix + "/" + part;
      const key = foldNameV1(prefix);
      const file = index === parts.length - 1;
      const former = claimed.get(key);
      if (former) {
        if (former.path !== prefix || former.file || file) {
          throw new Error(`Site paths collide on a portable file system: ${former.path} and ${prefix}`);
        }
      } else {
        claimed.set(key, { path: prefix, file });
      }
    }
  }
}

function parseManifest(bytes: Buffer): SiteReceipt {
  const manifest = JSON.parse(bytes.toString("utf8")) as SiteReceipt;
  if (validateJsonSchemaSubset({ ...schema.$defs.SiteManifestV1, $defs: schema.$defs }, manifest).length) throw new Error(`Invalid ${SITE_MANIFEST} in the destination`);
  for (const entry of manifest.files) if (isProtected(sitePath(entry.path))) throw new Error(`Manifest lists a protected file: ${entry.path}`);
  if (new Set(manifest.files.map(({ path }) => path)).size !== manifest.files.length) throw new Error(`Duplicate paths in ${SITE_MANIFEST}`);
  assertPortableSiteRosterV1(manifest.files);
  if (manifest.deployedRelease && !manifest.assetReleases?.includes(manifest.deployedRelease)) throw new Error(`Unknown deployed release in ${SITE_MANIFEST}`);
  return manifest;
}

/** 🔗️ Refuses a page that refers to anything but a file of the site itself. */
function checkReferences(page: string, html: string, files: ReadonlySet<string>): void {
  const markup = html.replace(/(<(script|style)\b[^>]*>)[\s\S]*?(<\/\2>)/gu, "$1$3").replace(/<link\s[^>]*\brel="canonical"[^>]*>/giu, "");
  for (const [, , double, single] of markup.matchAll(/<[a-z][^>]*?\s(href|src)\s*=\s*(?:"([^"]*)"|'([^']*)')/giu)) {
    const reference = double ?? single!;
    if (reference.startsWith("data:") || reference.startsWith("#")) continue;
    if (reference.startsWith("//") || /^[a-z][a-z0-9+.-]*:/iu.test(reference)) throw new Error(`${page} refers outside the site: ${reference}`);
    const url = new URL(reference, `https://site.invalid/${page}`);
    if (url.origin !== "https://site.invalid") throw new Error(`${page} refers outside the site: ${reference}`);
    let path = decodeURIComponent(url.pathname).slice(1);
    if (path === "" || path.endsWith("/")) path += "index.html";
    if (!files.has(path)) throw new Error(`${page} refers to a file the site does not hold: ${reference}`);
  }
}

const manifestText = ({ files, assetReleases, deployedRelease }: SiteReceipt): string =>
  JSON.stringify({ version: 1, assetReleases, deployedRelease, files: [...files].sort((left, right) => (left.path < right.path ? -1 : 1)).map(({ path, bytes, sha256 }) => ({ path, bytes, sha256 })) }, null, 1) + "\n";

/** 🧾️ Serializes the install receipt of a packaged site without taking ownership of checkout metadata. */
export function sitePromotionReceiptTextV1(files: readonly Readonly<ManifestEntry>[]): string {
  const receipt = manifestText({ files: files.filter(({ path }) => !isProtected(path)) });
  parseManifest(Buffer.from(receipt));
  return receipt;
}

const releasePath = (release: string): string => `r/${release}/`;

function assertSiteDeclarationV1(site: PlaygroundSiteV1, customPack = false): void {
  if (validateJsonSchemaSubset(schema, site).length) throw new Error("Invalid site declaration");
  if (site.staticLocalStorage && (site.releaseAssets || customPack)) throw new Error("Static local storage cannot use release assets or a custom packer");
  if (new Set(site.editors.map(editor => editor.variant)).size !== site.editors.length) throw new Error("A site declares each editor once");
}

async function sitePictureFileV1(root: string, name: string, stat?: SiteStatReaderV1): Promise<string> {
  const file = await existingFile(resolve(root), sitePath(name), stat);
  if (!file) throw new Error(`Missing site picture: ${name}`);
  return file;
}

/** 🔎️ Validates an authored declaration and its links through an observable filesystem. */
export async function validateSiteDeclarationV1(request: Readonly<{ site: PlaygroundSiteV1; siteRoot: string; stat?: SiteStatReaderV1; signal?: AbortSignal }>): Promise<void> {
  assertSiteDeclarationV1(request.site);
  for (const name of [request.site.icon, ...request.site.editors.map(editor => editor.picture)]) {
    request.signal?.throwIfAborted();
    await sitePictureFileV1(request.siteRoot, name, request.stat);
  }
}

type SiteRequestV1 = Readonly<{ buildOutput: string; siteRoot: string; site: PlaygroundSiteV1; destination: string; sourceFiles?: readonly string[]; sourceArtifactOwner?: string; stagingRoot?: string; assetRoot?: string; deployedRelease?: string; dryRun?: boolean; pack?: SitePackingV1; limits?: SiteLimitsV1; signal?: AbortSignal; packingProgress?: (path: string, completed: number, total: number) => void; progress?: (path: string, completed: number, total: number) => void }>;

export async function publishSiteV1(request: SiteRequestV1): Promise<SitePublicationReportV1> {
  const { site, signal } = request;
  const limits = request.limits ?? schema["x-semio-host-limits"];
  assertSiteDeclarationV1(site, Boolean(request.pack));
  const [buildOutput, destination] = await Promise.all([realpath(request.buildOutput), canonicalStaticSiteTargetV1(request.destination)]);
  if (contains(buildOutput, destination) || contains(destination, buildOutput)) throw new Error("The destination and the build output must not contain each other");
  const { sourceFiles, sourceArtifactOwner, stagingRoot } = request;
  const supplied = [sourceFiles, sourceArtifactOwner, stagingRoot].filter(value => value !== undefined).length;
  if (supplied !== 0 && supplied !== 3) throw new Error("Complete retained artifact scope required");
  const stage = await stageBuild(buildOutput, signal, supplied ? { files: sourceFiles!, owner: sourceArtifactOwner!, stagingRoot: stagingRoot! } : undefined);
  let packedStage: string | undefined;
  try {
    if (request.assetRoot !== undefined) await stagePackageAssets(stage, request.assetRoot, signal);
    if (site.staticLocalStorage) {
      await verifyBrowserIoContributions(stage, await listBuildOutputV1(stage, signal), signal);
      packedStage = await mkdtemp(join(dirname(stage), ".semio-local-site-"));
      await rm(packedStage, { recursive: true });
      await packLocalStaticSite({ source: stage, out: packedStage, signal, progress: ({ path, done, total }) => request.packingProgress?.(path, done, total) });
      return await writeSite(request, limits, packedStage, await listBuildOutputV1(packedStage, signal), destination);
    }
    const built = await (request.pack ?? packSiteV1)(stage, signal);
    return await writeSite(request, limits, stage, built, destination);
  } finally {
    await rm(stage, { recursive: true, force: true });
    if (packedStage) await rm(packedStage, { recursive: true, force: true });
  }
}

async function writeSite(request: SiteRequestV1, limits: SiteLimitsV1, stage: string, built: readonly SiteFileV1[], destination: string): Promise<SitePublicationReportV1> {
  const { site, signal } = request;
  await verifyBrowserIoContributions(stage, built, signal);
  const planned = new Map<string, Planned>();
  const add = (entry: Planned): void => {
    if (planned.has(entry.path)) throw new Error(`Two files claim the site path: ${entry.path}`);
    planned.set(entry.path, entry);
  };
  const generated = async (path: string, content: Buffer): Promise<void> => add({ path, content, bytes: content.length, sha256: hash(content) });
  const assets: Planned[] = [];
  for (const file of built) {
    signal?.throwIfAborted();
    const path = sitePath(file.path);
    if (isProtected(path) || REPLACED.has(path) || path === SITE_MANIFEST) continue;
    const source = join(stage, path);
    assets.push({ path, source, ...await fingerprint(source, signal) });
  }
  assets.sort((left, right) => left.path < right.path ? -1 : 1);
  const release = site.releaseAssets ? hash(Buffer.from(manifestText({ files: assets }))).slice(0, 12) : undefined;
  const prefix = release ? releasePath(release) : "";
  for (const file of assets) add({ ...file, path: prefix + file.path });
  const assetRoutes = release ? [...new Set(assets.map(({ path }) => {
    const slash = path.indexOf("/");
    return "/" + (slash === -1 ? path : path.slice(0, slash + 1));
  }))].sort() : undefined;
  const fontPath = built.map((file) => file.path).find((path) => /anta/iu.test(path) && /latin(?!-ext)/iu.test(path) && path.endsWith(".woff2"));
  const shell = await readFile(join(stage, "index.html"), "utf8");
  const picture = async (path: string, name: string): Promise<void> => {
    await generated(path, await readFile(await sitePictureFileV1(request.siteRoot, name)));
  };
  const packed = built.some((file) => file.path === PACKED_SITE_POLICY_V1.manifestFile) ? (JSON.parse(await readFile(join(stage, PACKED_SITE_POLICY_V1.manifestFile), "utf8")) as { files: { encodedBytes: number }[] }).files : [];
  const localManifest = site.staticLocalStorage ? JSON.parse(await readFile(join(stage, "semio-site.json"), "utf8")) as { files: { parts: { path: string; bytes: number }[] }[] } : undefined;
  const localParts = new Map(localManifest?.files.flatMap(file => file.parts.map(part => [part.path, part.bytes] as const)) ?? []);
  const packedBytes = packed.reduce((sum, file) => sum + file.encodedBytes, 0) + [...localParts.values()].reduce((sum, bytes) => sum + bytes, 0);
  const page = { fontPath: fontPath === undefined ? undefined : prefix + fontPath, assetBase: release ? "/" + prefix : undefined, assetRoutes, firstOpeningBytes: await firstDownloadBytesV1(stage, built, packedBytes, signal) };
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
  assertPortableSiteRosterV1(files);
  const oversized = files.filter((file) => file.bytes > limits.maxFileBytes);
  if (oversized.length) throw new Error(`Files over ${limits.maxFileBytes} bytes: ${oversized.map((file) => `${file.path} (${file.bytes})`).join(", ")}`);
  const totalBytes = files.reduce((sum, file) => sum + file.bytes, 0), budget = Math.min(site.budgetBytes, limits.maxTotalBytes);
  if (totalBytes > budget) throw new Error(`The site takes ${totalBytes} bytes, over its budget of ${budget}`);
  const paths = new Set(planned.keys());
  for (const file of files) if ("content" in file && file.path.endsWith(".html")) checkReferences(file.path, file.content.toString("utf8"), paths);

  signal?.throwIfAborted();
  const install = (target: string) => installSite(request, target, planned, files, totalBytes, limits, release);
  return request.dryRun ? install(destination) : withStaticSitePublicationLockV1(destination, install);
}


export type SiteAdoptionV1 = Readonly<{ path: string; sha256: string }>;

function validateAdoptions(adopt: readonly SiteAdoptionV1[]): void {
  const paths = new Set<string>();
  for (const grant of adopt) {
    if (validateJsonSchemaSubset({ ...schema.$defs.SiteAdoptionV1, $defs: schema.$defs }, grant).length) throw new Error("Invalid adoption authorization");
    const path = sitePath(grant.path);
    const folded = path.toLowerCase();
    if (path.includes(":") || isProtected(path) || folded === SITE_MANIFEST || folded === "r" || folded.startsWith("r/")) throw new Error(`Invalid protected or immutable adoption path: ${path}`);
    if (paths.has(folded)) throw new Error(`Duplicate adoption authorization: ${path}`);
    paths.add(folded);
  }
}

export type SitePromotionCandidateV1 = Readonly<{ receiptSha256: string; release?: string; files: readonly ManifestEntry[] }>;
export type SitePromotionRequestV1 = Readonly<{ candidate: string; receiptSha256: string; destination: string; deployedRelease?: string; dryRun?: boolean; requireExactReceipt?: boolean; expectedDestinationReceipt?: string; previousManifestSha256?: string; adopt?: readonly SiteAdoptionV1[]; limits?: SiteLimitsV1; signal?: AbortSignal; progress?: (path: string, completed: number, total: number) => void }>;

/** 🔎️ Verifies the pinned receipt and returns the files for the current publication. */
export async function readSitePromotionCandidateV1(candidate: string, receiptSha256: string, signal?: AbortSignal): Promise<SitePromotionCandidateV1> {
  if (!/^[0-9a-f]{64}$/u.test(receiptSha256)) throw new Error("Invalid candidate receipt digest");
  const root = await realpath(candidate);
  assertStaticSitePathsV1(root, [SITE_MANIFEST]);
  const receipt = await existing(root, SITE_MANIFEST);
  if (!receipt || hash(receipt) !== receiptSha256) throw new Error("Candidate receipt digest differs from its pin");
  const manifest = parseManifest(receipt), release = manifest.assetReleases?.at(-1);
  if (!manifest.files.some(({ path }) => path === "index.html")) throw new Error("Candidate site has no index.html");
  for (const entry of manifest.files) {
    signal?.throwIfAborted();
    if (entry.path === SITE_MANIFEST) throw new Error("Candidate receipt cannot list itself");
    assertStaticSitePathsV1(root, [entry.path]);
    const source = await existingFile(root, entry.path);
    if (!source) throw new Error(`Candidate file is missing: ${entry.path}`);
    const actual = await fingerprint(source, signal);
    if (actual.bytes !== entry.bytes || actual.sha256 !== entry.sha256) throw new Error(`Candidate file digest changed: ${entry.path}`);
  }
  if (!release) return { receiptSha256, files: manifest.files };
  const prefix = releasePath(release);
  const files = manifest.files.filter(({ path }) => !path.startsWith("r/") || path.startsWith(prefix));
  const assets = files.filter(({ path }) => path.startsWith(prefix)).map(file => ({ ...file, path: file.path.slice(prefix.length) }));
  if (!assets.length || hash(Buffer.from(manifestText({ files: assets }))).slice(0, 12) !== release) throw new Error("Candidate current release is invalid");
  return { receiptSha256, release, files };
}

/** 📦️ Installs the pinned candidate without rebuilding or consulting its contribution. */
export async function promoteSiteV1(request: SitePromotionRequestV1): Promise<SitePublicationReportV1> {
  const { signal } = request;
  validateAdoptions(request.adopt ?? []);
  if (request.expectedDestinationReceipt !== undefined && !/^(?:absent|[0-9a-f]{64})$/u.test(request.expectedDestinationReceipt)) throw new Error("Invalid expected destination receipt");
  if (request.previousManifestSha256 !== undefined && !/^[0-9a-f]{64}$/u.test(request.previousManifestSha256)) throw new Error("Invalid previous manifest digest");
  const [candidate, destination] = await Promise.all([realpath(request.candidate), canonicalStaticSiteTargetV1(request.destination)]);
  if (contains(candidate, destination) || contains(destination, candidate)) throw new Error("The destination and candidate must not contain each other");
  const view = await readSitePromotionCandidateV1(candidate, request.receiptSha256, signal);
  const pinnedReceipt = request.requireExactReceipt ? await existing(candidate, SITE_MANIFEST) : undefined;
  if (request.requireExactReceipt && (!pinnedReceipt || hash(pinnedReceipt) !== request.receiptSha256)) throw new Error("Candidate receipt changed before promotion");
  const limits = request.limits ?? schema["x-semio-host-limits"];
  const totalBytes = view.files.reduce((sum, file) => sum + file.bytes, 0);
  if (totalBytes > limits.maxTotalBytes || view.files.some(file => file.bytes > limits.maxFileBytes)) throw new Error("The candidate site exceeds the host budget");
  const stage = await mkdtemp(join(dirname(candidate), ".p"));
  try {
    const planned = new Map<string, ManifestEntry & { source: string }>();
    for (const file of view.files) {
      signal?.throwIfAborted();
      const source = await existingFile(candidate, file.path);
      if (!source) throw new Error(`Candidate file is missing: ${file.path}`);
      const slot = String(planned.size);
      assertStaticSitePathsV1(stage, [slot]);
      const privateFile = join(stage, slot);
      await copyFile(source, privateFile, constants.COPYFILE_FICLONE);
      const actual = await fingerprint(privateFile, signal);
      if (actual.bytes !== file.bytes || actual.sha256 !== file.sha256) throw new Error(`Candidate file digest changed: ${file.path}`);
      planned.set(file.path, { ...file, source: privateFile });
    }
    const paths = new Set(planned.keys());
    for (const file of planned.values()) if (file.path.endsWith(".html")) checkReferences(file.path, await readFile(file.source, "utf8"), paths);
    const files = [...planned.values()];
    const install = (target: string) => installSite(request, target, planned, files, totalBytes, limits, view.release, pinnedReceipt);
    return await withStaticSitePublicationLockV1(destination, install);
  } finally { await rm(stage, { recursive: true, force: true }); }
}

/** 💾️ Plans against the current destination and installs under its writer lock. */
async function installSite(request: Pick<SiteRequestV1, "signal" | "dryRun" | "deployedRelease" | "progress"> & Pick<SitePromotionRequestV1, "adopt" | "expectedDestinationReceipt" | "previousManifestSha256">, destination: string, planned: ReadonlyMap<string, Planned>, files: readonly Planned[], totalBytes: number, limits: SiteLimitsV1, release?: string, pinnedReceipt?: Buffer): Promise<SitePublicationReportV1> {
  const { signal } = request;
  if (!request.dryRun) await recoverStaticSite(destination);
  else if (await existingFile(`${destination}.publishing`, "journal.json")) throw new Error("An interrupted publication has to be recovered first");
  const priorReceipt = request.expectedDestinationReceipt !== undefined || pinnedReceipt ? await existing(destination, SITE_MANIFEST) : undefined;
  if (request.expectedDestinationReceipt !== undefined && (priorReceipt ? hash(priorReceipt) : "absent") !== request.expectedDestinationReceipt) {
    throw new Error("Destination receipt does not match the expected receipt");
  }
  if (request.previousManifestSha256 !== undefined) {
    const previousManifest = await existingFile(destination, "semio-release.json");
    if (!previousManifest || (await fingerprint(previousManifest, signal)).sha256 !== request.previousManifestSha256) {
      throw new Error("The previous manifest changed before site promotion");
    }
  }
  const before = await readManifest(destination), owned = new Map(before.files.map((entry) => [entry.path, entry.sha256]));
  if (!release && (before.assetReleases || request.deployedRelease)) throw new Error("The checkout requires versioned assets");
  const deployedRelease = request.deployedRelease ?? before.deployedRelease;
  const known = before.assetReleases ?? [];
  if (deployedRelease && !known.includes(deployedRelease)) throw new Error("The deployed release is missing from the checkout receipt");
  const keepFrom = deployedRelease ? Math.max(0, known.indexOf(deployedRelease) - 1) : 0;
  const assetReleases = release ? [...known.filter((id, index) => index >= keepFrom && id !== release), release] : undefined;
  const retainedRoots = assetReleases?.filter((id) => id !== release).map(releasePath) ?? [];
  const retained = before.files.filter(({ path }) => retainedRoots.some((root) => path.startsWith(root)));
  const retainedPaths = new Set(retained.map(({ path }) => path));
  const retainedBytes = retained.reduce((sum, file) => sum + file.bytes, 0);
  if (totalBytes + retainedBytes > limits.maxTotalBytes || retained.some((file) => file.bytes > limits.maxFileBytes)) throw new Error("The retained site exceeds the host budget");
  if (release && known.includes(release)) {
    const root = releasePath(release);
    const previous = before.files.filter(({ path }) => path.startsWith(root));
    const incoming = files.filter(({ path }) => path.startsWith(root));
    if (manifestText({ files: previous }) !== manifestText({ files: incoming })) throw new Error(`The immutable release changed: ${release}`);
  }
  for (const entry of retained) {
    signal?.throwIfAborted();
    const present = await existingFile(destination, entry.path);
    if (!present || (await fingerprint(present, signal)).sha256 !== entry.sha256) throw new Error(`A retained asset is missing or changed: ${entry.path}`);
  }
  const written: string[] = [], unchanged: string[] = [], removed: string[] = [], replaced: string[] = [];
  const unmanaged = new Set<string>(), adoptions = new Map((request.adopt ?? []).map(({ path, sha256 }) => [path, sha256]));
  const ownedPaths = new Set([...owned.keys()].map(path => path.toLowerCase()));
  for (const path of adoptions.keys()) if (ownedPaths.has(path.toLowerCase())) throw new Error(`Adoption authorization targets an owned file: ${path}`);
  for (const file of files) {
    signal?.throwIfAborted();
    const present = await existingFile(destination, file.path);
    if (present) {
      const current = (await fingerprint(present, signal)).sha256;
      const previous = owned.get(file.path), authorized = adoptions.get(file.path);
      if (authorized !== undefined) {
        if (current !== authorized) throw new Error(`Adoption digest changed: ${file.path}`);
        adoptions.delete(file.path);
      }
      if (current === file.sha256) {
        unchanged.push(file.path);
        if (previous === undefined && authorized === undefined) {
          if (release && file.path.startsWith(releasePath(release))) throw new Error(`An unmanaged file occupies an immutable release path: ${file.path}`);
          unmanaged.add(file.path);
        }
        continue;
      }
      if (previous === undefined) {
        if (authorized === undefined) throw new Error(`Refusing to replace a file no publication wrote: ${file.path}`);
      } else if (current !== previous) throw new Error(`Refusing to replace a locally edited site file: ${file.path}`);
      replaced.push(file.path);
    }
    written.push(file.path);
  }
  if (adoptions.size) throw new Error(`Unused adoption authorization: ${adoptions.keys().next().value}`);
  for (const entry of before.files) {
    signal?.throwIfAborted();
    if (planned.has(entry.path) || retainedPaths.has(entry.path)) continue;
    const present = await existingFile(destination, entry.path);
    if (!present) continue;
    if ((await fingerprint(present, signal)).sha256 !== entry.sha256) throw new Error(`Refusing to remove a locally edited site file: ${entry.path}`);
    removed.push(entry.path);
  }
  unchanged.push(...retainedPaths);
  assertStaticSiteInstallationPathsV1(destination, [...files.map(file => file.path), ...removed, ...replaced, SITE_MANIFEST]);
  const report: SitePublicationReportV1 = { dryRun: request.dryRun === true, ...(release ? { release } : {}), files: [...files, ...retained].map(({ path, bytes }) => ({ path, bytes })), written, unchanged, removed, totalBytes: totalBytes + retainedBytes };
  const manifest = manifestText({ files: [...files.filter(file => !unmanaged.has(file.path)), ...retained], assetReleases, deployedRelease });
  if (pinnedReceipt && manifestText(parseManifest(pinnedReceipt)) !== manifest) throw new Error("The planned Pages receipt differs from the pinned candidate");
  const unchangedReceipt = pinnedReceipt ? priorReceipt?.equals(pinnedReceipt) : manifest === manifestText(before);
  if (request.dryRun || (!written.length && !removed.length && unchangedReceipt)) return report;

  signal?.throwIfAborted();
  const { staged } = await prepareStaticSiteInstallationV1(destination);
  try {
    for (const path of written) {
      signal?.throwIfAborted();
      const file = planned.get(path)!, incoming = join(staged, path);
      await mkdir(dirname(incoming), { recursive: true });
      if ("source" in file) await copyFile(file.source, incoming, constants.COPYFILE_FICLONE);
      else await writeFile(incoming, file.content);
    }
    await writeFile(join(staged, SITE_MANIFEST), pinnedReceipt ?? manifest);
    const remove = [...replaced, ...removed];
    if (await existingFile(destination, SITE_MANIFEST)) remove.push(SITE_MANIFEST);
    const assets = release ? written.filter(path => path.startsWith(releasePath(release))) : [];
    const assetPaths = new Set(assets);
    const add = [...assets, ...written.filter(path => path !== "index.html" && !assetPaths.has(path)), SITE_MANIFEST];
    if (written.includes("index.html")) add.push("index.html");
    let completed = 0;
    await installPreparedStaticSiteV1(destination, { remove, add }, {
      signal,
      progress: (_done, _total, path) => { if (path !== SITE_MANIFEST) request.progress?.(path, ++completed, written.length); },
    });
  } catch (error) {
    await recoverStaticSite(destination);
    throw error;
  }
  return report;
}
