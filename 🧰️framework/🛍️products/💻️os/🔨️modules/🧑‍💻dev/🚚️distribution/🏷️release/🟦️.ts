import { PACKED_SITE_POLICY_V1, packedSiteManifestTextV1 } from "../../../🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🟦️.ts";
import type { ScriptInvocation } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
/** 🏷️ Turns a finished distribution into a publishable static release: gzip component cores under content-hashed names, offline service worker, boot page, licences file and release manifest. */
import { tmpdir } from "node:os";
import { collectHeldReleaseNoticesV1, collectReleaseNoticesV1 } from "../📜️notices/🚪️collect/🟦️.ts";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { mkdtemp, copyFile, mkdir, readdir, readFile, rm, stat, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { pipeline } from "node:stream/promises";
import { createGzip } from "node:zlib";
import sites from "../🪪️site/🔣️.json" with { type: "json" };
import { notFoundAppPageV1 } from "../🧭️recovery/🟦️.ts";
import { sitePromotionReceiptTextV1, SITE_MANIFEST } from "../../🌐️site/📤️publication/🟦️.ts";

export type ReleaseFile = { readonly path: string; readonly bytes: number; readonly sha256: string; readonly content?: { readonly bytes: number; readonly sha256: string }; readonly start?: true };
export type ReleaseKind = "preview" | "release";
export type ReleaseLanguageV1 = "en" | "de";
export type ReleaseSiteV1 = { readonly name: string; readonly host: string; readonly components: readonly string[]; readonly text: Readonly<Record<ReleaseLanguageV1, Readonly<Record<"title" | "summary" | "description" | "loading" | "starting" | "unsaved" | "preview", string>>>>; readonly social?: Readonly<{ image: string; width: number; height: number; source: string }>; readonly icons?: readonly Readonly<{ size: number; source: string }>[]; readonly readme?: Readonly<Record<ReleaseLanguageV1, string>>; };
export type Release = { readonly schema: "semio.release/v1"; readonly kind: ReleaseKind; readonly version: string; readonly entry: string; readonly files: readonly ReleaseFile[] };
export type ReleaseProgress = { readonly done: number; readonly total: number; readonly path: string };
export type ReleaseOptions = { readonly source: string; readonly output: string; readonly licences?: readonly { readonly title: string; readonly file: string }[]; readonly signal?: AbortSignal; readonly progress?: (progress: ReleaseProgress) => void; readonly limit?: number; readonly workspace?: string; readonly start?: readonly string[]; readonly kind?: ReleaseKind; readonly site: ReleaseSiteV1 };

const CORE = /\.core\d*\.wasm$/u;
const MODULE = import.meta.dirname;
const DEVELOPMENT = /(?:\.map|\.d\.ts)$|(?:^|\/)(?:🧾️sources\.json|🧾️transpile\.json|\.semio-artifact\.json|\.DS_Store)$/u;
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

/** 🗜️ Writes each component core as `<stem>-<content hash>.wasm.gz.bin` and points its binding at that name. */
async function compressCores(source: string, output: string, files: readonly string[], options: ReleaseOptions): Promise<Map<string, { path: string; content: { bytes: number; sha256: string } }>> {
  const renamed = new Map<string, { path: string; content: { bytes: number; sha256: string } }>();
  const cores = files.filter(path => CORE.test(path));
  const bindings = new Map<string, string>();
  for (const [index, path] of cores.entries()) {
    options.signal?.throwIfAborted();
    options.progress?.({ done: index, total: cores.length, path });
    const content = await measure(join(source, path), options.signal);
    const target = path.replace(/\.wasm$/u, "-" + content.sha256.slice(0, 16) + ".wasm.gz.bin");
    await mkdir(dirname(join(output, target)), { recursive: true });
    const handle = await (await import("node:fs/promises")).open(join(output, target), "wx");
    await pipeline(createReadStream(join(source, path)), createGzip({ level: 9 }), handle.createWriteStream(), { signal: options.signal });
    renamed.set(path, { path: target, content });
    const binding = path.replace(CORE, ".js");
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

/** 📄️ Replaces the one entry module of a page by the boot module and gives the page its description, with no fixed language. */
export function releasePageV1(html: string, boot: string, site: ReleaseSiteV1): { readonly html: string; readonly entry: string } {
  const scripts = [...html.matchAll(/<script\b[^>]*\btype="module"[^>]*\bsrc="([^"]+)"[^>]*><\/script>/gu)];
  if (scripts.length !== 1) throw new Error("The page needs exactly one entry module, found " + scripts.length);
  const page = html
    .replace(scripts[0]![0], `<script type="module" src="/${boot}"></script>`)
    .replace(/\s*<link\b[^>]*\brel="modulepreload"[^>]*>/gu, "")
    .replace(/(<link\b[^>]*\bhref=")\.\//gu, "$1/")
    .replace(/<html\b[^>]*>/u, "<html>")
    .replace(/<title>[^<]*<\/title>/u, `<title>${escaped(site.name)}</title>\n    <meta name="description" content="${escaped(Object.values(site.text).map(text => text.summary).join(" / "))}" />${preview(site)}`);
  return { html: page, entry: decodeURIComponent(scripts[0]![1]!).replace(/^\.?\//u, "") };
}

/** 🚚️ Stages the release of `source` into the empty folder `output`; cancellable, reporting one step per file. */
export async function stageReleaseV1(options: ReleaseOptions): Promise<Release> {
  const source = resolve(options.source), output = resolve(options.output), limit = options.limit ?? 100 * 1024 * 1024;
  await mkdir(output, { recursive: true });
  if ((await readdir(output)).length) throw new Error("The release folder must be empty: " + output);
  const generated = new Set([SITE_MANIFEST, "semio-release.json", "semio-offline.js", ".nojekyll"]);
  const files = (await list(source)).filter(path => !DEVELOPMENT.test(path) && path !== "404.html" && !generated.has(path));
  if (!files.includes("index.html")) throw new Error("The distribution has no index.html");
  const renamed = await compressCores(source, output, files, options);
  const fill = (await readFile(join(MODULE, "../🪣️fill/🟨️.js"), "utf8")).replace(/^export /mu, "");
  const support = (await readFile(join(MODULE, "../🚀️boot/🩺️support/🟨️.js"), "utf8")).replace(/^export /gmu, "");
  const bootText = `const SITE = ${JSON.stringify({ text: options.site.text })};\n` + fill + support + await readFile(join(MODULE, "../🚀️boot/🟨️.js"), "utf8");
  const boot = `semio-boot-${digest(bootText).slice(0, 16)}.js`;
  let entry = "";
  for (const [index, path] of files.entries()) {
    options.signal?.throwIfAborted();
    options.progress?.({ done: index, total: files.length, path });
    if (renamed.has(path)) continue;
    const target = join(output, path);
    await mkdir(dirname(target), { recursive: true });
    if (path === "index.html") {
      const page = releasePageV1(await readFile(join(source, path), "utf8"), boot, options.site);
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
  const hashed = new Map([...renamed.values()].map(row => [row.path, row.content]));
  const published: ReleaseFile[] = [];
  const first = new Set([...(options.start ?? []).map(path => renamed.get(path)?.path ?? path), "index.html", "404.html", boot, entry, PACKED_SITE_POLICY_V1.manifestFile]);
  for (const path of await list(output)) {
    options.signal?.throwIfAborted();
    const facts = await measure(join(output, path), options.signal);
    if (facts.bytes > limit) throw new Error(`${path} has ${facts.bytes} bytes, over the limit of ${limit}; splitting it into parts is needed`);
    if (path.endsWith(".d.ts") || path === ".nojekyll" || path === "CNAME" || path === "README.md") continue;
    const content = hashed.get(path);
    published.push({ path, ...facts, ...(content ? { content } : {}), ...(first.has(path) ? { start: true as const } : {}) });
  }
  const kind: ReleaseKind = options.kind ?? "preview";
  const release: Release = { schema: "semio.release/v1", kind, version: digest(JSON.stringify([kind, published])), entry, files: published };
  const worker = `const RELEASE = ${JSON.stringify(release)};\n${fill}${await readFile(join(MODULE, "../📴️offline/🟨️.js"), "utf8")}`;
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
  await writeFile(join(output, SITE_MANIFEST), receipt);
  return release;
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
