import { PACKED_SITE_POLICY_V1, packedSiteManifestTextV1 } from "../../../🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🟦️.ts";
import { withArtifactByteStreamV1 } from "../../../🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import { browserCoreName, isCompressedBrowserCore } from "../../../🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️cores/🟦️.ts";
import type { ScriptInvocation } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
/** 🏷️ Turns a finished distribution into a publishable static release: gzip component cores under content-hashed names, offline service worker, boot page, licences file and release manifest. */
import { tmpdir } from "node:os";
import { collectHeldReleaseNoticesV1, collectReleaseNoticesV1 } from "../📜️notices/🚪️collect/🟦️.ts";
import { createHash } from "node:crypto";
import { constants, createReadStream, createWriteStream } from "node:fs";
import { mkdtemp, copyFile, mkdir, readdir, readFile, rm, stat, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { pipeline } from "node:stream/promises";
import { createGunzip, createGzip } from "node:zlib";
import sites from "../🪪️site/🔣️.json" with { type: "json" };
import { notFoundAppPageV1 } from "../🧭️recovery/🟦️.ts";
import { sitePromotionReceiptTextV1, SITE_MANIFEST } from "../../🌐️site/📤️publication/🟦️.ts";
import { withStaticSitePublicationLockV1 } from "../🌐️static-site/📤️installation/🟦️.ts";

export type ReleaseFile = { readonly path: string; readonly bytes: number; readonly sha256: string; readonly content?: { readonly bytes: number; readonly sha256: string }; readonly start?: true };
export type ReleaseKind = "preview" | "release";
export type ReleaseLanguageV1 = "en" | "de";
export type ReleaseSiteV1 = { readonly name: string; readonly host: string; readonly components: readonly string[]; readonly text: Readonly<Record<ReleaseLanguageV1, Readonly<Record<"title" | "summary" | "description" | "loading" | "starting" | "unsaved" | "preview", string>>>>; readonly social?: Readonly<{ image: string; width: number; height: number; source: string }>; readonly icons?: readonly Readonly<{ size: number; source: string }>[]; readonly readme?: Readonly<Record<ReleaseLanguageV1, string>>; };
export type Release = { readonly schema: "semio.release/v1"; readonly kind: ReleaseKind; readonly version: string; readonly entry: string; readonly files: readonly ReleaseFile[] };
export type ReleaseProgress = { readonly done: number; readonly total: number; readonly path: string };
export type ReleaseOptions = { readonly source: string; readonly output: string; readonly licences?: readonly { readonly title: string; readonly file: string }[]; readonly signal?: AbortSignal; readonly progress?: (progress: ReleaseProgress) => void; readonly limit?: number; readonly workspace?: string; readonly start?: readonly string[]; readonly coreContent?: readonly (CoreBytes & { readonly path: string })[]; readonly kind?: ReleaseKind; readonly site: ReleaseSiteV1 };

const MODULE = import.meta.dirname;
const DEVELOPMENT = /(?:\.map|\.d\.ts)$|(?:^|\/)(?:🧾️sources\.json|🧾️transpile\.json|\.semio-artifact\.json|\.semio-vite-sources\.json|\.DS_Store)$/u;
const iconName = (size: number): string => `icon-${size}.png`;
const WEBMANIFEST = "manifest.webmanifest";
const escaped = (text: string): string => text.replace(/[&<>"]/gu, one => `&#${one.charCodeAt(0)};`);
const digest = (bytes: string | Uint8Array): string => createHash("sha256").update(bytes).digest("hex");

/** 🗂️ Lists the files of a folder as sorted slash-separated relative paths. */
async function list(root: string, directory = ""): Promise<string[]> {
  const entries = await readdir(join(root, directory), { withFileTypes: true });
  const nested = await Promise.all(entries.map(entry => {
    const path = directory ? directory + "/" + entry.name : entry.name;
    if (entry.isSymbolicLink()) throw new Error("Symlink in distribution: " + path);
    return entry.isDirectory() ? list(root, path) : Promise.resolve([path]);
  }));
  return nested.flat().sort();
}

/** 🔏️ Streams a file through SHA-256 without holding it in memory. */
async function measure(file: string, signal?: AbortSignal): Promise<{ bytes: number; sha256: string }> {
  const hash = createHash("sha256");
  let bytes = 0;
  for await (const chunk of createReadStream(file, { signal })) { hash.update(chunk as Buffer); bytes += (chunk as Buffer).length; }
  return { bytes, sha256: hash.digest("hex") };
}

/** 🧮️ Measures a prepared gzip core while enforcing its attested decoded boundary. */
export async function measurePackedCore(file: string, signal?: AbortSignal, expected?: CoreBytes) {
  const packed = measureChunks(), decoded = measureChunks(expected?.bytes);
  await withArtifactByteStreamV1(file,input=>pipeline(input,packed.read,createGunzip(),async (chunks:AsyncIterable<Buffer>)=>{
    for await(const chunk of decoded.read(chunks))void chunk;
  },{signal}),signal);
  return { file: packed.finish(), content: checkCoreContent(decoded.finish(), expected) };
}

type CoreBytes = { bytes: number; sha256: string };
type GeneratedCore = { path: string; content: CoreBytes; file: CoreBytes };

function measureChunks(maximum?: number) {
  const hash = createHash("sha256");
  let bytes = 0;
  return {
    async *read(chunks: AsyncIterable<Buffer>) {
      for await (const chunk of chunks) {
        bytes += chunk.length;
        if (maximum !== undefined && bytes > maximum) throw new Error("Decoded core exceeds its attested size");
        hash.update(chunk);
        yield chunk;
      }
    },
    finish: (): CoreBytes => ({ bytes, sha256: hash.digest("hex") }),
  };
}


function checkCoreContent(content: CoreBytes, expected?: CoreBytes): CoreBytes {
  if (expected && (content.bytes !== expected.bytes || content.sha256 !== expected.sha256)) throw new Error("Decoded core differs from its attested bytes");
  return content;
}

/** 🗜️ Streams each raw core once, naming its gzip output for the bytes actually compressed. */
async function compressCores(source: string, output: string, files: readonly string[], options: ReleaseOptions, expected: ReadonlyMap<string, CoreBytes>): Promise<Map<string, GeneratedCore>> {
  const renamed = new Map<string, GeneratedCore>();
  const cores = files.filter(path => browserCoreName.test(path));
  if (cores.length === 0) return renamed;
  const bindings = new Map<string, string>();
  const scratch = await mkdtemp(join(output, ".semio-cores-"));
  try {
    for (const [index, path] of cores.entries()) {
      options.signal?.throwIfAborted();
      options.progress?.({ done: index, total: cores.length, path });
      const proof = expected.get(path);
      const temp = join(scratch, String(index)), decoded = measureChunks(proof?.bytes), encoded = measureChunks();
      await pipeline(createReadStream(join(source, path), { signal: options.signal }), decoded.read, createGzip({ level: 9 }), encoded.read, createWriteStream(temp, { flags: "wx" }), { signal: options.signal });
      const content = checkCoreContent(decoded.finish(), proof), file = encoded.finish();
      const target = path.replace(/\.wasm$/u, "-" + content.sha256.slice(0, 16) + ".wasm.gz.bin");
      await mkdir(dirname(join(output, target)), { recursive: true });
      options.signal?.throwIfAborted();
      await copyFile(temp, join(output, target), constants.COPYFILE_EXCL | constants.COPYFILE_FICLONE);
      renamed.set(path, { path: target, content, file });
      const binding = path.replace(browserCoreName, ".js");
      if (!files.includes(binding)) throw new Error("Missing binding for component core: " + path);
      const text = bindings.get(binding) ?? await readFile(join(source, binding), "utf8");
      const name = path.slice(path.lastIndexOf("/") + 1), next = target.slice(target.lastIndexOf("/") + 1);
      const replaced = text.replace(new RegExp(`getCoreModule\\((['"])${name.replaceAll(".", "\\.")}\\1\\)`, "gu"), `getCoreModule($1${next}$1)`);
      if (replaced === text) throw new Error("Binding does not request its core: " + path);
      bindings.set(binding, replaced);
    }
    for (const [binding, text] of bindings) {
      await mkdir(dirname(join(output, binding)), { recursive: true });
      await writeFile(join(output, binding), text, { flag: "wx" });
    }
  } finally { await rm(scratch, { recursive: true, force: true }); }
  return renamed;
}

/** 🪪️ The site a playground variant publishes as.
 * @see ../🪪️site/🧬️schema/🔣️.json */
export function releaseSiteV1(variant: string): ReleaseSiteV1 {
  const site = (sites as Readonly<Record<string, ReleaseSiteV1>>)[variant];
  if (!site) throw new Error("No static site is declared for the variant " + variant);
  return site;
}

/** 📣️ The tags a link preview reads: address, title, summary and picture of the site. */
function preview(site: ReleaseSiteV1): string {
  const manifest = site.icons?.length ? `\n    <link rel="manifest" href="/${WEBMANIFEST}" />` : "";
  if (!site.social) return manifest;
  const origin = `https://${site.host}/`, summary = Object.values(site.text).map(text => text.summary).join(" / ");
  const rows: readonly (readonly [string, string])[] = [["og:type", "website"], ["og:url", origin], ["og:title", site.name], ["og:description", summary], ["og:image", origin + site.social.image], ["og:image:width", String(site.social.width)], ["og:image:height", String(site.social.height)]];
  return manifest + `\n    <link rel="canonical" href="${origin}" />` + rows.map(([property, content]) => `\n    <meta property="${property}" content="${escaped(content)}" />`).join("") + `\n    <meta name="twitter:card" content="summary_large_image" />`;
}

/** 📱️ The installable-application manifest of a site that declares icons. */
export function releaseWebManifestV1(site: ReleaseSiteV1): string {
  const description = Object.values(site.text).map(text => text.summary).join(" / ");
  const icons = site.icons!.map(({ size }) => ({ src: iconName(size), sizes: `${size}x${size}`, type: "image/png" }));
  return `${JSON.stringify({ name: site.name, short_name: site.name, description, start_url: "./", scope: "./", display: "standalone", background_color: "#001117", theme_color: "#001117", icons }, null, 2)}\n`;
}

/** 📖️ The README of the repository a site is published from. */
export function releaseReadmeV1(site: ReleaseSiteV1): string {
  return `# ${site.name}\n\nhttps://${site.host}\n\n${Object.values(site.readme!).join("\n\n")}\n`;
}


/** 🎬️ Defers only styles the verified startup download already owns. */
function deferStartupStyles(html: string, startup: ReadonlySet<string>): string {
  return html.replace(/<link\b[^>]*>/giu, tag => {
    if (!/\srel=(["'])stylesheet\1/iu.test(tag)) return tag;
    return tag.replace(/(\s)href=(["'])([^"']+)\2/iu, (attribute, whitespace: string, quote: string, href: string) => {
      let path;
      try { path = decodeURIComponent(href.split(/[?#]/u, 1)[0]!).replace(/^\.?\//u, ""); }
      catch { return attribute; }
      return startup.has(path) ? whitespace + "data-semio-startup-style=" + quote + href + quote : attribute;
    });
  });
}

/** 🛟 Shows a reload action if the generated boot script cannot be delivered. */
function watchReleaseBoot() {
  const scriptMarker = "data-semio-release-entry";
  const finish = (event: Event) => {
    const script = event.target;
    if (!(script instanceof HTMLScriptElement) || !script.hasAttribute(scriptMarker)) return;
    document.removeEventListener("load", finish, true);
    document.removeEventListener("error", finish, true);
    if (event.type !== "error") return;

    const show = () => {
      const language = (navigator.languages ?? [navigator.language])
        .map(tag => tag.toLowerCase().split(/[-_]/u)[0])
        .find(tag => tag === "en" || tag === "de");
      const messages = { en: ["The editor could not start.", "Reload"], de: ["Der Editor konnte nicht gestartet werden.", "Neu laden"] } as const;
      const [message, reload] = language ? messages[language] : [
        messages.en[0] + " / " + messages.de[0],
        messages.en[1] + " / " + messages.de[1],
      ] as const;
      const panel = document.createElement("section"), status = document.createElement("p"), button = document.createElement("button");
      panel.setAttribute("data-semio-entry-failed", "");
      if (language) panel.lang = language;
      panel.style.cssText = "margin:1rem;font:1rem system-ui";
      status.setAttribute("role", "alert");
      status.textContent = message;
      button.type = "button";
      button.textContent = reload;
      button.addEventListener("click", () => location.reload());
      panel.append(status, button);
      document.body.append(panel);
    };
    if (document.body) show();
    else document.addEventListener("DOMContentLoaded", show, { once: true });
  };
  document.addEventListener("load", finish, true);
  document.addEventListener("error", finish, true);
}

/** 📄️ Replaces the one entry module of a page by the boot module and gives the page its description, with no fixed language. */
export function releasePageV1(html: string, boot: string, site: ReleaseSiteV1, startup: ReadonlySet<string> = new Set()): { readonly html: string; readonly entry: string } {
  const scripts = [...html.matchAll(/<script\b[^>]*\btype="module"[^>]*\bsrc="([^"]+)"[^>]*><\/script>/gu)];
  if (scripts.length !== 1) throw new Error("The page needs exactly one entry module, found " + scripts.length);
  const page = html
    .replace(scripts[0]![0], () => `<script>(${watchReleaseBoot.toString()})();</script><script type="module" src="/${boot}" data-semio-release-entry></script>`)
    .replace(/\s*<link\b[^>]*\brel="modulepreload"[^>]*>/gu, "")
    .replace(/(<link\b[^>]*\bhref=")\.\//gu, "$1/")
    .replace(/<html\b[^>]*>/u, "<html>")
    .replace(/<title>[^<]*<\/title>/u, `<title>${escaped(site.name)}</title>\n    <meta name="description" content="${escaped(Object.values(site.text).map(text => text.summary).join(" / "))}" />${preview(site)}`);
  return { html: deferStartupStyles(page, startup), entry: decodeURIComponent(scripts[0]![1]!).replace(/^\.?\//u, "") };
}

/** 🚚️ Stages the release of `source` into the empty folder `output`; cancellable, reporting one step per file. */
export async function stageReleaseV1(options: ReleaseOptions): Promise<Release> {
  const candidate = await prepareReleaseV1(options);
  await candidate.publishReceipt(options.signal);
  return candidate.release;
}

type PreparedReleaseV1 = Readonly<{ release: Release; publishReceipt(signal?: AbortSignal): Promise<void> }>;

/** 🧾️ Prepares a site for checks that must settle before it can have a promotion receipt. */
export async function prepareReleaseV1(options: ReleaseOptions): Promise<PreparedReleaseV1> {
  options.signal?.throwIfAborted();
  const source = resolve(options.source), output = resolve(options.output);
  await mkdir(output, { recursive: true });
  return withStaticSitePublicationLockV1(output, async heldOutput => {
    if ((await readdir(heldOutput)).length) throw new Error("The release folder must be empty: " + heldOutput);
    return writeReleaseFiles(options, source, heldOutput);
  });
}

async function writeReleaseFiles(options: ReleaseOptions, source: string, output: string): Promise<PreparedReleaseV1> {
  const limit = options.limit ?? 100 * 1024 * 1024;
  const generated = new Set([SITE_MANIFEST, "semio-release.json", "semio-offline.js", ".nojekyll"]);
  const files = (await list(source)).filter(path => !DEVELOPMENT.test(path) && path !== "404.html" && !generated.has(path));
  if (!files.includes("index.html")) throw new Error("The distribution has no index.html");
  const expected = new Map((options.coreContent ?? []).map(row => [row.path, row]));
  if (expected.size !== (options.coreContent?.length ?? 0) || [...expected.keys()].some(path => !files.includes(path) || !(browserCoreName.test(path) || isCompressedBrowserCore(path)))) throw new Error("Invalid attested core set");
  const renamed = await compressCores(source, output, files, options, expected);
  const fill = (await readFile(join(MODULE, "../🪣️fill/🟨️.js"), "utf8")).replace(/^export /mu, "");
  const support = (await readFile(join(MODULE, "../🚀️boot/🩺️support/🟨️.js"), "utf8")).replace(/^export /gmu, "");
  const bootText = `const SITE = ${JSON.stringify({ text: options.site.text })};\n` + fill + support + await readFile(join(MODULE, "../🚀️boot/🟨️.js"), "utf8");
  const boot = `semio-boot-${digest(bootText).slice(0, 16)}.js`;
  const startup = new Set(options.start);
  let entry = "";
  for (const [index, path] of files.entries()) {
    options.signal?.throwIfAborted();
    options.progress?.({ done: index, total: files.length, path });
    if (renamed.has(path)) continue;
    const target = join(output, path);
    await mkdir(dirname(target), { recursive: true });
    if (path === "index.html") {
      const page = releasePageV1(await readFile(join(source, path), "utf8"), boot, options.site, startup);
      entry = page.entry;
      await writeFile(target, page.html);
    } else {
      try { await stat(target); } catch { await copyFile(join(source, path), target); }
    }
  }
  if (!files.includes(entry)) throw new Error("The entry module is not part of the distribution: " + entry);
  await writeFile(join(output, "404.html"), notFoundAppPageV1(await readFile(join(output, "index.html"), "utf8")));
  const workspace = options.workspace ?? resolve(MODULE, "../../../../../../..");
  const { social, icons } = options.site;
  for (const image of [...(social ? [{ name: social.image, source: social.source }] : []), ...(icons ?? []).map(icon => ({ name: iconName(icon.size), source: icon.source }))]) {
    if (files.includes(image.name)) throw new Error("The distribution already holds the site image " + image.name);
    await copyFile(join(workspace, image.source), join(output, image.name));
  }
  if (icons?.length) await writeFile(join(output, WEBMANIFEST), releaseWebManifestV1(options.site), { flag: "wx" });
  if (!files.includes(PACKED_SITE_POLICY_V1.manifestFile)) await writeFile(join(output, PACKED_SITE_POLICY_V1.manifestFile), packedSiteManifestTextV1([]), { flag: "wx", signal: options.signal });
  await writeFile(join(output, boot), bootText);
  if (options.site.readme) await writeFile(join(output, "README.md"), releaseReadmeV1(options.site));
  const notices = await Promise.all((options.licences ?? []).map(async row => `==== ${row.title} ====\n\n${await readFile(row.file, "utf8")}`));
  await writeFile(join(output, "LICENSES.txt"), notices.join("\n\n"));
  const generatedCores = new Map([...renamed.values()].map(row => [row.path, row]));
  const published: ReleaseFile[] = [];
  const first = new Set([...(options.start ?? []).map(path => renamed.get(path)?.path ?? path), "index.html", "404.html", boot, entry, PACKED_SITE_POLICY_V1.manifestFile, ...(icons?.length ? [WEBMANIFEST, ...icons.map(icon => iconName(icon.size))] : [])]);
  for (const path of await list(output)) {
    options.signal?.throwIfAborted();
    const file = join(output, path);
    const generatedCore = generatedCores.get(path);
    const preparedCore = generatedCore === undefined && isCompressedBrowserCore(path) ? await measurePackedCore(file, options.signal, expected.get(path)) : undefined;
    const facts = preparedCore?.file ?? await measure(file, options.signal);
    if (generatedCore && (facts.bytes !== generatedCore.file.bytes || facts.sha256 !== generatedCore.file.sha256)) throw new Error("The generated core changed during staging: " + path);
    if (facts.bytes > limit) throw new Error(`${path} has ${facts.bytes} bytes, over the limit of ${limit}; splitting it into parts is needed`);
    if (path.endsWith(".d.ts") || path === ".nojekyll" || path === "CNAME" || path === "README.md") continue;
    const content = generatedCore?.content ?? preparedCore?.content;
    published.push({ path, ...facts, ...(content ? { content } : {}), ...(first.has(path) ? { start: true as const } : {}) });
  }
  const kind: ReleaseKind = options.kind ?? "preview";
  const workerBody = fill + await readFile(join(MODULE, "../📴️offline/🟨️.js"), "utf8");
  const release: Release = { schema: "semio.release/v1", kind, version: digest(JSON.stringify([kind, published, digest(workerBody)])), entry, files: published };
  const worker = `const RELEASE = ${JSON.stringify(release)};\n${workerBody}`;
  const installFiles = [
    { path: "semio-release.json", content: JSON.stringify(release) },
    { path: "semio-offline.js", content: worker },
    { path: ".nojekyll", content: "" },
  ];
  await Promise.all(installFiles.map(({ path, content }) => writeFile(join(output, path), content)));
  const receipt = sitePromotionReceiptTextV1([
    ...published,
    ...installFiles.map(({ path, content }) => ({ path, bytes: Buffer.byteLength(content), sha256: digest(content) })),
  ]);
  return Object.freeze({
    release,
    async publishReceipt(signal?: AbortSignal) {
      signal?.throwIfAborted();
      await writeFile(join(output, SITE_MANIFEST), receipt, { flag: "wx" });
    },
  });
}

/** 📚️ The notices shipped with a site: the repository licences and every third-party crate, package and font; a missing or unknown licence stops the release.
 * @see ../📜️notices/🟦️.ts */
export async function releaseLicencesV1(workspace: string, variant: string): Promise<{ title: string; file: string }[]> {
  const notices = await collectReleaseNoticesV1(workspace, await mkdtemp(join(tmpdir(), "semio-notices-")), variant, releaseSiteV1(variant).components);
  if (notices.problems.length) throw new Error("Licence notices are incomplete:\n" + notices.problems.join("\n"));
  return [{ title: "semio", file: join(workspace, "LICENSE.md") }, { title: "semio assets", file: join(workspace, "🧰️framework/🔨️modules/🖼️assets/LICENSE.md") }, ...notices.rows];
}

/** 📚️ Collects licence rows under the issued reader and removes its scratch after the consumer settles. */
export async function withReleaseHeldLicencesV1<T>(workspace: string, variant: string, invocation: ScriptInvocation, consume: (rows: readonly { title: string; file: string }[]) => Promise<T>): Promise<T> {
  const output = await mkdtemp(join(tmpdir(), "semio-notices-"));
  try {
    const notices = await collectHeldReleaseNoticesV1(workspace, output, variant, releaseSiteV1(variant).components, invocation);
    if (notices.problems.length) throw new Error("Licence notices are incomplete:\n" + notices.problems.join("\n"));
    return await consume([{ title: "semio", file: join(workspace, "LICENSE.md") }, { title: "semio assets", file: join(workspace, "🧰️framework/🔨️modules/🖼️assets/LICENSE.md") }, ...notices.rows]);
  } finally { await rm(output, { recursive: true, force: true }); }
}

if (process.argv[1] && resolve(process.argv[1]) === join(MODULE, "🟦️.ts")) {
  const [source, output, started] = process.argv.slice(2);
  if (!source || !output) throw new Error("usage: release <distribution> <empty release folder> [start-files.json]");
  const kind = process.env.SEMIO_RELEASE_KIND ?? "preview";
  if (kind !== "preview" && kind !== "release") throw new Error("SEMIO_RELEASE_KIND is preview or release, not " + kind);
  const variant = process.env.SEMIO_RELEASE_VARIANT ?? "draw";
  const start: readonly string[] | undefined = started ? JSON.parse(await readFile(started, "utf8")) : undefined;
  const control = new AbortController();
  for (const signal of ["SIGINT", "SIGTERM"] as const) process.once(signal, () => control.abort());
  const release = await stageReleaseV1({ source, output, start, kind, site: releaseSiteV1(variant), signal: control.signal, licences: await releaseLicencesV1(resolve(MODULE, "../../../../../../.."), variant), progress: ({ done, total, path }) => console.log(`[release] ${done + 1}/${total} ${path}`) });
  console.log(`[release] ${release.files.length} files, ${(release.files.reduce((sum, file) => sum + file.bytes, 0) / 1e6).toFixed(1)} MB, version ${release.version.slice(0, 16)}`);
}
