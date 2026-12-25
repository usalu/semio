import { createHash } from "node:crypto";
import { lstat, mkdir, mkdtemp, readdir, readFile, rename, rm, rmdir, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve, sep } from "node:path";
import { gunzipSync } from "node:zlib";
import type { StaticSiteManifest } from "./🛰️routes/🟦️.ts";
import { validateJsonSchemaSubset } from "@semio-tech/schema-validator-rs/index";
import rules from "./📏️rules/🔣️.json" with { type: "json" };
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

export type StaticSiteText = Readonly<{ en: string; de: string }>;
export type StaticSite = Readonly<{ host: string; panes: readonly string[]; engines?: readonly string[]; packages?: readonly string[]; omit?: readonly string[]; name: string; title: StaticSiteText; description: StaticSiteText; image: string; imageAlt: StaticSiteText }>;
export type StaticSiteReceipt = Readonly<{ version: 1; host: string; files: readonly Readonly<{ path: string; bytes: number; sha256: string }>[] }>;
export type StaticSiteRules = typeof rules;
/** 🧮️ What a publication does to the checkout, by path. */
export type StaticSiteChanges = Readonly<{ write: readonly string[]; replace: readonly string[]; remove: readonly string[]; unchanged: readonly string[] }>;
export type StaticSitePublicationInput = Readonly<{
  source: string;
  target: string;
  site: StaticSite;
  image: Uint8Array;
  forbiddenWords?: readonly string[];
  rules?: StaticSiteRules;
  /** 🔍️ Stages and checks everything outside the checkout and reports the changes without making one. */
  dryRun?: boolean;
  changes?: (changes: StaticSiteChanges) => void;
  signal?: AbortSignal;
  progress?: (row: Readonly<{ phase: "stage" | "apply"; done: number; total: number; path: string }>) => void;
}>;

const OG_IMAGE = "og-image.png";
const fail = (en: string, de: string): never => { throw new Error(`${en} / ${de}`); };
const attribute = (text: string): string => text.replaceAll("&", "&amp;").replaceAll('"', "&quot;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");
const exists = (path: string) => lstat(path).then(facts => facts, () => undefined);
const platformPath = (root: string, path: string): string => join(root, ...path.split("/"));

/** 🧬️ Refuses a value that does not match the named definition of the static-site schema. */
function requireDefinition<T>(value: unknown, definition: keyof typeof schema.definitions): T {
  const errors = validateJsonSchemaSubset(schema.definitions[definition], value, schema);
  if (errors.length) fail(`Invalid static site ${definition}: ${errors.join("; ")}`, `Ungültige statische Seite (${definition}): ${errors.join("; ")}`);
  return value as T;
}

/** 🔎️ Every rule a published file breaks, as `<kind>: <match>`.
 * @see ./📏️rules/🔣️.json */
export function staticSiteFindings(bytes: Uint8Array, forbiddenWords: readonly string[] = [], applied: StaticSiteRules = rules): readonly string[] {
  const text = Buffer.from(bytes.buffer, bytes.byteOffset, bytes.byteLength).toString("latin1");
  const words = forbiddenWords.filter(word => word.length >= 3).map(word => ({ kind: "user-name", pattern: `(?<![A-Za-z0-9])${Buffer.from(word).toString("latin1").replace(/[.*+?^${}()|[\]\\]/gu, "\\$&")}(?![A-Za-z0-9])` }));
  return [...applied.forbidden, ...words].flatMap(rule => { const match = new RegExp(rule.pattern, "u").exec(text); return match ? [`${rule.kind}: ${match[0].slice(0, 80)}`] : []; });
}

/** 🏷️ Rewrites the document head with bilingual title, description and Open Graph tags; the reader's first supported language is applied before the app boots, none is preferred by the script. */
export function staticSiteHtml(html: string, site: StaticSite): string {
  const origin = `https://${site.host}/`, description = `${site.description.en} · ${site.description.de}`, title = site.title.en;
  const meta = (key: "name" | "property", name: string, content: string): string => `<meta ${key}="${name}" content="${attribute(content)}" />`;
  const locales = JSON.stringify({ en: [site.title.en, site.description.en], de: [site.title.de, site.description.de] }).replaceAll("<", "\\u003c");
  const head = [
    `<title>${attribute(title)}</title>`,
    meta("name", "description", description),
    `<link rel="canonical" href="${origin}" />`,
    meta("property", "og:type", "website"),
    meta("property", "og:site_name", site.name),
    meta("property", "og:url", origin),
    meta("property", "og:title", title),
    meta("property", "og:description", description),
    meta("property", "og:locale", "en_US"),
    meta("property", "og:locale:alternate", "de_DE"),
    meta("property", "og:image", `${origin}${OG_IMAGE}`),
    meta("property", "og:image:alt", `${site.imageAlt.en} · ${site.imageAlt.de}`),
    meta("name", "twitter:card", "summary"),
    `<script>(()=>{const t=${locales};const l=(navigator.languages||[]).map(v=>v.slice(0,2).toLowerCase()).find(v=>v in t);if(!l)return;document.documentElement.lang=l;document.title=t[l][0];document.querySelector('meta[name="description"]').content=t[l][1];})()</script>`,
  ].join("\n    ");
  const stripped = html.replace(/[ \t]*<title>[\s\S]*?<\/title>\n?/giu, "").replace(/[ \t]*<meta\s[^>]*(?:name="(?:description|twitter:card)"|property="og:[^"]*")[^>]*>\n?/giu, "").replace(/[ \t]*<link\s[^>]*rel="canonical"[^>]*>\n?/giu, "");
  if (!/<\/head>/iu.test(stripped) || !/<html[\s>]/iu.test(stripped)) fail("index.html has no html and head element", "index.html hat kein html- und head-Element");
  return stripped.replace(/<html(\s[^>]*)?>/iu, (_, rest: string | undefined) => `<html lang="en"${(rest ?? "").replace(/\slang="[^"]*"/iu, "")}>`).replace(/[ \t]*<\/head>/iu, () => `    ${head}\n  </head>`);
}

/** 🧭️ The deep-link recovery page: the app itself with every relative URL resolved against the domain root, so the requested path survives. */
export function staticSiteNotFoundHtml(index: string): string {
  return index.replace(/<head(\s[^>]*)?>/iu, head => `${head}\n    <base href="/" />\n    <meta name="robots" content="noindex" />`);
}

/** ✂️ Whether a site leaves a built path out: a folder pattern ends in `/`, a `*.suffix` pattern names a file type. */
export function staticSiteOmits(omit: readonly string[], path: string): boolean {
  return omit.some(pattern => pattern.startsWith("*") ? path.endsWith(pattern.slice(1)) : path.startsWith(pattern));
}

/** 🌲️ Publishable files of a built site as sorted `/` paths; links and hidden entries other than `.nojekyll` refuse. */
async function sourceFiles(root: string, applied: StaticSiteRules, omit: readonly string[], prefix = ""): Promise<string[]> {
  const files: string[] = [];
  for (const entry of await readdir(join(root, prefix), { withFileTypes: true })) {
    const path = `${prefix}${entry.name}`;
    if (applied.skippedNames.includes(entry.name) || applied.skippedSuffixes.some(suffix => entry.name.endsWith(suffix)) || staticSiteOmits(omit, entry.isDirectory() ? `${path}/` : path)) continue;
    if (entry.name.startsWith(".") && path !== ".nojekyll") fail(`Hidden entry in the build: ${path}`, `Versteckter Eintrag im Build: ${path}`);
    if (entry.isDirectory()) files.push(...await sourceFiles(root, applied, omit, `${path}/`));
    else if (entry.isFile()) files.push(path);
    else fail(`Only plain files can be published: ${path}`, `Nur gewöhnliche Dateien sind veröffentlichbar: ${path}`);
  }
  return files.sort();
}

/** 🧵️ The split files of a packed build: each must join to the bytes its manifest names, and the joined content obeys the same rules as a plain file. */
async function splitFindings(source: string, built: readonly string[], forbiddenWords: readonly string[], applied: StaticSiteRules): Promise<string[]> {
  if (!built.includes("semio-site.json")) return [];
  const manifest = JSON.parse(await readFile(join(source, "semio-site.json"), "utf8")) as StaticSiteManifest, findings: string[] = [];
  for (const file of manifest.files) {
    const parts = await Promise.all(file.parts.map(part => readFile(platformPath(source, part.path.slice(1))).catch(() => undefined)));
    let bytes: Uint8Array | undefined;
    try { bytes = parts.every(part => part) ? gunzipSync(Buffer.concat(parts as Buffer[])) : undefined; } catch { bytes = undefined; }
    if (!bytes || bytes.length !== file.bytes || createHash("sha256").update(bytes).digest("hex") !== file.sha256) findings.push(`${file.path}: parts: they do not join to the file`);
    else findings.push(...staticSiteFindings(bytes, forbiddenWords, applied).map(finding => `${file.path}: ${finding}`));
    findings.push(...file.parts.filter(part => !built.includes(part.path.slice(1))).map(part => `${part.path}: parts: the site leaves out a part of ${file.path}`));
  }
  return findings;
}

/** 🪪️ The target must be the site's own checkout: a directory with `.git` and a `CNAME` naming the site host. */
async function requireCheckout(target: string, host: string): Promise<void> {
  const facts = await exists(target);
  const cname = await readFile(join(target, "CNAME"), "utf8").catch(() => "");
  if (!facts?.isDirectory() || !await exists(join(target, ".git")) || cname.trim() !== host) fail(`${target} is not the checkout of ${host}: it needs .git and a CNAME naming that host`, `${target} ist nicht der Checkout von ${host}: benötigt .git und eine CNAME mit diesem Host`);
}

/** 🧹️ Removes the now empty parent directories of a removed file, never the root. */
async function pruneEmpty(root: string, path: string): Promise<void> {
  for (let parent = dirname(platformPath(root, path)); parent.startsWith(root + sep); parent = dirname(parent)) {
    try { await rmdir(parent); } catch { return; }
  }
}

type Journal = Readonly<{ remove: readonly string[]; add: readonly string[] }>;

/** ⏪️ Undoes an interrupted apply from its journal: files that were moved in leave, files that were moved out return. */
export async function recoverStaticSite(target: string): Promise<boolean> {
  const root = resolve(target), work = `${root}.publishing`, journalPath = join(work, "journal.json");
  const text = await readFile(journalPath, "utf8").catch(() => undefined);
  if (text === undefined) { await rm(work, { recursive: true, force: true }); return false; }
  const journal = JSON.parse(text) as Journal;
  for (const path of journal.add) {
    if (await exists(platformPath(join(work, "new"), path))) continue;
    await rm(platformPath(root, path), { force: true });
    await pruneEmpty(root, path);
  }
  for (const path of journal.remove) {
    const backup = platformPath(join(work, "old"), path);
    if (!await exists(backup)) continue;
    await mkdir(dirname(platformPath(root, path)), { recursive: true });
    await rename(backup, platformPath(root, path));
  }
  await rm(work, { recursive: true, force: true });
  return true;
}

/** 📤️ Publishes a built single-host site into its checkout. Everything is staged and checked beside the target first; the swap replaces exactly the files the previous receipt owns and is journalled, so it completes as a whole or is undone.
 * `.git`, `CNAME`, `README.md` and every file no earlier publication wrote stay untouched.
 * @see https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits */
export async function publishStaticSite(input: StaticSitePublicationInput): Promise<StaticSiteReceipt> {
  const applied = input.rules ?? rules, source = resolve(input.source), target = resolve(input.target), site = requireDefinition<StaticSite>(input.site, "Site");
  if (source === target || source.startsWith(target + sep) || target.startsWith(source + sep)) fail("Source and target must be separate folders", "Quelle und Ziel müssen getrennte Ordner sein");
  await requireCheckout(target, site.host);
  if (!input.dryRun) await recoverStaticSite(target);
  else if (await exists(join(`${target}.publishing`, "journal.json"))) fail("An interrupted publication has to be recovered first", "Eine unterbrochene Veröffentlichung muss zuerst wiederhergestellt werden");
  const receiptText = await readFile(join(target, applied.receipt), "utf8").catch(() => undefined);
  const previous = receiptText === undefined ? undefined : requireDefinition<StaticSiteReceipt>(JSON.parse(receiptText), "Receipt");
  if (previous && previous.host !== site.host) fail(`The receipt belongs to ${previous.host}`, `Der Beleg gehört zu ${previous.host}`);
  const owned = new Set(previous ? [...previous.files.map(file => file.path), applied.receipt] : []);
  const built = await sourceFiles(source, applied, site.omit ?? []);
  if (!built.includes("index.html")) fail("The build has no index.html", "Dem Build fehlt index.html");
  if (built.includes("CNAME") && (await readFile(join(source, "CNAME"), "utf8")).trim() !== site.host) fail("The build was made for another host", "Der Build wurde für einen anderen Host erstellt");
  if (built.some(path => path === "README.md" || path === OG_IMAGE)) fail("The build ships a reserved file", "Der Build enthält eine reservierte Datei");
  const index = staticSiteHtml(await readFile(join(source, "index.html"), "utf8"), site), encode = (text: string) => new TextEncoder().encode(text);
  const generated = new Map<string, Uint8Array>([["index.html", encode(index)], ["404.html", encode(staticSiteNotFoundHtml(index))], [".nojekyll", new Uint8Array()], [OG_IMAGE, input.image]]);
  const paths = [...new Set([...built.filter(path => path !== "CNAME"), ...generated.keys()])].sort();
  const work = input.dryRun ? await mkdtemp(join(tmpdir(), "static-site-plan-")) : `${target}.publishing`, staged = join(work, "new"), files: StaticSiteReceipt["files"][number][] = [];
  let applying = false;
  try {
    let total = 0;
    const findings: string[] = await splitFindings(source, built, input.forbiddenWords ?? [], applied);
    for (const [done, path] of paths.entries()) {
      input.signal?.throwIfAborted();
      const bytes = generated.get(path) ?? await readFile(platformPath(source, path));
      total += bytes.length;
      if (platformPath(target, path).length > applied.maximumPathUnits) fail(`Path exceeds ${applied.maximumPathUnits} characters: ${path}`, `Pfad länger als ${applied.maximumPathUnits} Zeichen: ${path}`);
      if (bytes.length >= applied.maximumFileBytes) findings.push(`${path}: file-size: ${bytes.length}`);
      if (total >= applied.maximumTotalBytes) fail(`The site reaches ${applied.maximumTotalBytes} bytes`, `Die Seite erreicht ${applied.maximumTotalBytes} Bytes`);
      findings.push(...staticSiteFindings(bytes, input.forbiddenWords, applied).map(finding => `${path}: ${finding}`), ...staticSiteFindings(encode(path), input.forbiddenWords, applied).map(finding => `${path}: ${finding}`));
      if (!owned.has(path) && await exists(platformPath(target, path))) findings.push(`${path}: foreign-file: not written by an earlier publication`);
      await mkdir(dirname(platformPath(staged, path)), { recursive: true });
      await writeFile(platformPath(staged, path), bytes);
      files.push({ path, bytes: bytes.length, sha256: createHash("sha256").update(bytes).digest("hex") });
      input.progress?.({ phase: "stage", done: done + 1, total: paths.length, path });
    }
    if (findings.length) fail(`Publication refused:\n${findings.join("\n")}`, `Veröffentlichung verweigert (${findings.length} Befunde)`);
    const receipt = requireDefinition<StaticSiteReceipt>({ version: 1, host: site.host, files }, "Receipt");
    const before = new Map(previous?.files.map(file => [file.path, file.sha256]));
    input.changes?.({
      write: files.filter(file => !before.has(file.path)).map(file => file.path),
      replace: files.filter(file => before.has(file.path) && before.get(file.path) !== file.sha256).map(file => file.path),
      remove: [...before.keys()].filter(path => !paths.includes(path)).sort(),
      unchanged: files.filter(file => before.get(file.path) === file.sha256).map(file => file.path),
    });
    if (input.dryRun) { await rm(work, { recursive: true, force: true }); return receipt; }
    await writeFile(join(staged, applied.receipt), `${JSON.stringify(receipt, null, 1)}\n`);
    const journal: Journal = { remove: [...owned], add: [...paths, applied.receipt] };
    input.signal?.throwIfAborted();
    await writeFile(join(work, "journal.json"), JSON.stringify(journal));
    applying = true;
    for (const path of journal.remove) {
      if (!await exists(platformPath(target, path))) continue;
      await mkdir(dirname(platformPath(join(work, "old"), path)), { recursive: true });
      await rename(platformPath(target, path), platformPath(join(work, "old"), path));
      await pruneEmpty(target, path);
    }
    for (const [done, path] of journal.add.entries()) {
      await mkdir(dirname(platformPath(target, path)), { recursive: true });
      await rename(platformPath(staged, path), platformPath(target, path));
      input.progress?.({ phase: "apply", done: done + 1, total: journal.add.length, path });
    }
    await rm(join(work, "journal.json"));
    await rm(work, { recursive: true, force: true });
    return receipt;
  } catch (error) {
    if (applying) await recoverStaticSite(target);
    else await rm(work, { recursive: true, force: true });
    throw error;
  }
}
