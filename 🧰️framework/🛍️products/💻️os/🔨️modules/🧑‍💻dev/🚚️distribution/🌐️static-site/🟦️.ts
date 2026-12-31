import { createHash } from "node:crypto";
import { lstat, mkdir, mkdtemp, readdir, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve, sep } from "node:path";
import { promisify } from "node:util";
import { createInflateRaw, gunzip } from "node:zlib";
import { isCompressedBrowserCore } from "../../../🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️cores/🟦️.ts";
import { staticSitePartDigestV1, type StaticSiteManifest } from "./🛰️routes/🟦️.ts";
import { validateJsonSchemaSubset } from "@semio-tech/schema-validator-rs/index";
import { assertStaticSiteInstallationPathsV1, installPreparedStaticSiteV1, prepareStaticSiteInstallationV1, recoverStaticSite, withStaticSitePublicationLockV1 } from "./📤️installation/🟦️.ts";
import { staticSitePathIsReleasedV1, staticSiteStableRootsV1, type StaticSiteReleasePaths } from "./📦️pack/🏷️release/🟦️.ts";
export { recoverStaticSite } from "./📤️installation/🟦️.ts";
import { notFoundAppPageV1 } from "../🧭️recovery/🟦️.ts";
export { notFoundAppPageV1 as staticSiteNotFoundHtml };
import rules from "./📏️rules/🔣️.json" with { type: "json" };
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

export type StaticSiteText = Readonly<{ en: string; de: string }>;
export type StaticSite = Readonly<{ host: string; panes: readonly string[]; engines?: readonly string[]; packages?: readonly string[]; omit?: readonly string[]; startupRoots?: readonly string[]; onDemandRoots?: readonly string[]; requiredFiles?: readonly (string | readonly string[])[]; requiredApps?: readonly Readonly<{ descriptor: string; app: string }>[]; documentStorage?: "application"; versioned?: StaticSiteReleasePaths; name: string; title: StaticSiteText; description: StaticSiteText; image: string; imageAlt: StaticSiteText }>;
export type StaticSiteReceipt = Readonly<{ version: 1; host: string; release?: string; deployedRelease?: string; files: readonly Readonly<{ path: string; bytes: number; sha256: string }>[] }>;
export type StaticSiteRules = typeof rules;
/** 🧮️ What a publication does to the checkout, by path. */
export type StaticSiteChanges = Readonly<{ write: readonly string[]; replace: readonly string[]; remove: readonly string[]; unchanged: readonly string[] }>;
export type StaticSitePublicationInput = Readonly<{
  source: string;
  target: string;
  site: StaticSite;
  image: Uint8Array;
  /** 📑️ Known checkout bytes to verify when admitting an existing installation without a receipt. */
  baseline?: StaticSiteReceipt;
  /** 🧷️ Pins the checkout receipt seen before an external proof, or requires no receipt when null. */
  expectedPreviousReceiptSha256?: string | null;
  verifiedPreview?: Readonly<{ scope: "distribution" | "publication"; receipt: StaticSiteReceipt }>;
  /** 📌️ Independently confirmed deployed release to retain until a later publication advances it. */
  deployedRelease?: string;
  forbiddenWords?: readonly string[];
  rules?: StaticSiteRules;
  /** 🔍️ Stages and checks everything outside the checkout and reports the changes without making one. */
  dryRun?: boolean;
  changes?: (changes: StaticSiteChanges) => void;
  inspectPreview?: (staged: string, receipt: StaticSiteReceipt) => void | Promise<void>;
  signal?: AbortSignal;
  progress?: (row: Readonly<{ phase: "verify" | "stage" | "apply"; done: number; total: number; path: string }>) => void;
}>;

const decompressGzip = promisify(gunzip);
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

/** 🧬️ Admits a site against the published schema. */
export function admitStaticSiteV1(value: unknown): StaticSite {
  return requireDefinition<StaticSite>(value, "Site");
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

/** ✂️ Whether a site leaves a built path out: a folder pattern ends in `/`, a `*.suffix` pattern names a file type. */
export function staticSiteOmits(omit: readonly string[], path: string): boolean {
  return omit.some(pattern => pattern.startsWith("*") ? path.endsWith(pattern.slice(1)) : path.startsWith(pattern));
}

/** 🌲️ Publishable files of a built site as sorted `/` paths; links and hidden entries other than `.nojekyll` refuse. */
async function sourceFiles(root: string, applied: StaticSiteRules, omit: readonly string[], versioned: boolean, signal?: AbortSignal, prefix = ""): Promise<string[]> {
  signal?.throwIfAborted();
  const files: string[] = [];
  for (const entry of await readdir(join(root, prefix), { withFileTypes: true })) {
    signal?.throwIfAborted();
    const path = `${prefix}${entry.name}`;
    const logicalPath = versioned ? path.replace(/^r\/[a-f0-9]{12}\//u, "") : path;
    if (applied.skippedNames.includes(entry.name) || applied.skippedSuffixes.some(suffix => entry.name.endsWith(suffix)) || staticSiteOmits(omit, entry.isDirectory() ? `${logicalPath}/` : logicalPath)) continue;
    if (entry.name.startsWith(".") && path !== ".nojekyll") fail(`Hidden entry in the build: ${path}`, `Versteckter Eintrag im Build: ${path}`);
    if (entry.isDirectory()) files.push(...await sourceFiles(root, applied, omit, versioned, signal, `${path}/`));
    else if (entry.isFile()) files.push(path);
    else fail(`Only plain files can be published: ${path}`, `Nur gewöhnliche Dateien sind veröffentlichbar: ${path}`);
  }
  return files.sort();
}

type ByteRange = Readonly<{ start: number; end: number }>;
type VerifiedPackedPart = Readonly<{ bytes: number; sha256: string; deflate: readonly ByteRange[] | undefined }>;

/** 🗜️ Locates deflate payloads only in canonical gzip members with no optional metadata. */
async function canonicalGzipDeflateRanges(bytes: Uint8Array, maximumOutputBytes: number): Promise<readonly ByteRange[] | undefined> {
  const ranges: ByteRange[] = [];
  let offset = 0;
  while (offset < bytes.length) {
    if (bytes.length - offset < 18 || bytes[offset] !== 0x1f || bytes[offset + 1] !== 0x8b || bytes[offset + 2] !== 8 || bytes[offset + 3] !== 0) return undefined;
    const start = offset + 10;
    const inflater = createInflateRaw({ maxOutputLength: maximumOutputBytes });
    const consumed = await new Promise<number | undefined>(resolve => {
      inflater.on("data", () => undefined);
      inflater.once("end", () => resolve(inflater.bytesWritten));
      inflater.once("error", () => resolve(undefined));
      inflater.end(bytes.subarray(start));
    });
    if (consumed === undefined || consumed <= 0) return undefined;
    const end = start + consumed;
    if (end + 8 > bytes.length) return undefined;
    ranges.push({ start, end });
    offset = end + 8;
  }
  return ranges.length ? ranges : undefined;
}

function staticSiteFindingsOutside(bytes: Uint8Array, excluded: readonly ByteRange[], forbiddenWords: readonly string[], applied: StaticSiteRules): readonly string[] {
  const findings: string[] = [];
  let offset = 0;
  for (const range of excluded) {
    if (range.start > offset) findings.push(...staticSiteFindings(bytes.subarray(offset, range.start), forbiddenWords, applied));
    offset = Math.max(offset, range.end);
  }
  if (offset < bytes.length) findings.push(...staticSiteFindings(bytes.subarray(offset), forbiddenWords, applied));
  return findings;
}

function intersectByteRanges(left: readonly ByteRange[], right: readonly ByteRange[]): readonly ByteRange[] {
  return left.flatMap(a => right.flatMap(b => {
    const start = Math.max(a.start, b.start), end = Math.min(a.end, b.end);
    return start < end ? [{ start, end }] : [];
  }));
}

function recordVerifiedPackedPart(parts: Map<string, VerifiedPackedPart>, path: string, bytes: number, sha256: string, deflate: readonly ByteRange[] | undefined): void {
  const previous = parts.get(path);
  parts.set(path, { bytes, sha256, deflate: previous ? previous.deflate && deflate ? intersectByteRanges(previous.deflate, deflate) : undefined : deflate });
}

/** 🧵️ Admits packed module entries and checks that every split file joins to its declared bytes. */
async function packedFindings(source: string, built: readonly string[], manifest: StaticSiteManifest | undefined, forbiddenWords: readonly string[], applied: StaticSiteRules, { signal, progress }: Pick<StaticSitePublicationInput, "signal" | "progress">): Promise<Readonly<{ findings: string[]; parts: ReadonlyMap<string, VerifiedPackedPart> }>> {
  signal?.throwIfAborted();
  if (!manifest) return { findings: [], parts: new Map() };
  const findings: string[] = [];
  const verifiedParts = new Map<string, VerifiedPackedPart>();
  const unsafeParts = new Set<string>();
  const paths = new Set(built.map(path => "/" + path));
  const modules = new Set(built.filter(path => /\.m?js$/u.test(path)).map(path => "/" + path.split("/").map(encodeURIComponent).join("/")));
  if (!Array.isArray(manifest.entries) || !manifest.entries.length) findings.push("semio-site.json: module entry required");
  else for (const entry of manifest.entries) {
    const path = typeof entry === "string" ? entry.split(/[?#]/u, 1)[0] : undefined;
    if (path === undefined || !modules.has(path)) findings.push(`semio-site.json: module entry omitted: ${typeof entry === "string" ? entry : "<invalid>"}`);
  }
  for (const [done, file] of manifest.files.entries()) {
    progress?.({ phase: "verify", done, total: manifest.files.length, path: file.path });
    signal?.throwIfAborted();
    const missing = file.parts.filter(part => !paths.has(part.path));
    if (missing.length) {
      for (const part of file.parts) unsafeParts.add(part.path.replace(/^\//u, ""));
      findings.push(...missing.map(part => `${part.path}: parts: the site leaves out a part of ${file.path}`));
      continue;
    }
    const parts = await Promise.all(file.parts.map(part => readFile(platformPath(source, part.path.slice(1)), { signal }).catch(() => { signal?.throwIfAborted(); return undefined; })));
    let bytes: Uint8Array | undefined, joined: Buffer | undefined;
    try {
      if (parts.every((part, index) => {
        const row = file.parts[index]!;
        return part !== undefined && part.length === row.bytes && createHash("sha256").update(part).digest("hex") === staticSitePartDigestV1(row.path);
      })) {
        joined = Buffer.concat(parts as Buffer[]);
        bytes = file.encoding === "identity" ? joined : await decompressGzip(joined, { maxOutputLength: Math.min(file.bytes, applied.maximumTotalBytes) });
      }
    } catch { bytes = undefined; }
    signal?.throwIfAborted();
    if (!bytes || bytes.length !== file.bytes || createHash("sha256").update(bytes).digest("hex") !== file.sha256) {
      for (const part of file.parts) unsafeParts.add(part.path.replace(/^\//u, ""));
      findings.push(`${file.path}: parts: they do not join to the file`);
      continue;
    }
    const compressedCore = isCompressedBrowserCore(file.path);
    const decodedCore = compressedCore ? await decompressGzip(bytes, { maxOutputLength: applied.maximumTotalBytes }).catch(() => undefined) : undefined;
    signal?.throwIfAborted();
    const deflate = file.encoding !== "identity" || (compressedCore && decodedCore !== undefined) ? await canonicalGzipDeflateRanges(joined!, applied.maximumTotalBytes) : undefined;
    signal?.throwIfAborted();
    const scanned = file.encoding === "identity" && deflate ? staticSiteFindingsOutside(bytes, deflate, forbiddenWords, applied) : staticSiteFindings(bytes, forbiddenWords, applied);
    findings.push(...scanned.map(finding => `${file.path}: ${finding}`));
    if (compressedCore) {
      if (decodedCore) findings.push(...staticSiteFindings(decodedCore, forbiddenWords, applied).map(finding => `${file.path}: ${finding}`));
      else findings.push(`${file.path}: compressed-core: invalid or exceeds the decoded size limit`);
    }
    const canExclude = deflate !== undefined && (!compressedCore || decodedCore !== undefined);
    let offset = 0;
    for (let index = 0; index < file.parts.length; index++) {
      const part = file.parts[index]!, data = parts[index] as Buffer, digest = staticSitePartDigestV1(part.path);
      const ranges = canExclude ? deflate!.flatMap(range => {
        const start = Math.max(range.start, offset), end = Math.min(range.end, offset + data.length);
        return start < end ? [{ start: start - offset, end: end - offset }] : [];
      }) : undefined;
      if (digest) recordVerifiedPackedPart(verifiedParts, part.path.replace(/^\//u, ""), part.bytes, digest, ranges);
      offset += data.length;
    }
  }
  for (const path of unsafeParts) verifiedParts.delete(path);
  if (manifest.files.length) progress?.({ phase: "verify", done: manifest.files.length, total: manifest.files.length, path: manifest.files.at(-1)!.path });
  signal?.throwIfAborted();
  return { findings, parts: verifiedParts };
}

/** 🪪️ The target must be the site's own checkout: a directory with `.git` and a `CNAME` naming the site host. */
async function requireCheckout(target: string, host: string): Promise<void> {
  const facts = await exists(target);
  const cname = await readFile(join(target, "CNAME"), "utf8").catch(() => "");
  if (!facts?.isDirectory() || !await exists(join(target, ".git")) || cname.trim() !== host) fail(`${target} is not the checkout of ${host}: it needs .git and a CNAME naming that host`, `${target} ist nicht der Checkout von ${host}: benötigt .git und eine CNAME mit diesem Host`);
}

/** 📤️ Publishes a built single-host site into its checkout. Everything is staged and checked beside the target first; the swap replaces exactly the files the previous receipt owns and is journalled, so it completes as a whole or is undone.
 * `.git`, `CNAME`, `README.md` and every file no earlier publication wrote stay untouched.
 * @see https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits */
export async function publishStaticSite(input: StaticSitePublicationInput): Promise<StaticSiteReceipt> {
  input.signal?.throwIfAborted();
  if (input.inspectPreview && !input.dryRun) fail("Preview inspection requires a dry run", "Die Vorschauprüfung benötigt einen Testlauf");
  const source = resolve(input.source), target = resolve(input.target), site = admitStaticSiteV1(input.site);
  if (source === target || source.startsWith(target + sep) || target.startsWith(source + sep)) fail("Source and target must be separate folders", "Quelle und Ziel müssen getrennte Ordner sein");
  await requireCheckout(target, site.host);
  return input.dryRun ? publishBuiltSite(input, source, target, site) : withStaticSitePublicationLockV1(target, checkout => publishBuiltSite(input, source, checkout, site));
}

async function publishBuiltSite(input: StaticSitePublicationInput, source: string, target: string, site: StaticSite): Promise<StaticSiteReceipt> {
  const applied = input.rules ?? rules;
  if (!input.dryRun) await recoverStaticSite(target);
  else if (await exists(join(`${target}.publishing`, "journal.json"))) fail("An interrupted publication has to be recovered first", "Eine unterbrochene Veröffentlichung muss zuerst wiederhergestellt werden");
  const receiptPath = join(target, applied.receipt), receiptStatus = await exists(receiptPath);
  if (receiptStatus && (!receiptStatus.isFile() || input.baseline)) fail("The checkout already has a publication receipt", "Die Arbeitskopie hat bereits einen Veröffentlichungsbeleg");
  const receiptBytes = receiptStatus ? await readFile(receiptPath, { signal: input.signal }) : undefined;
  if (input.expectedPreviousReceiptSha256 !== undefined) {
    const actual = receiptBytes === undefined ? null : createHash("sha256").update(receiptBytes).digest("hex");
    if (actual !== input.expectedPreviousReceiptSha256) fail("Pages checkout receipt changed after verification", "Der Beleg der Pages-Arbeitskopie hat sich nach der Prüfung geändert");
  }
  const evidence = receiptBytes === undefined ? input.baseline : JSON.parse(receiptBytes.toString("utf8"));
  const previous = evidence === undefined ? undefined : requireDefinition<StaticSiteReceipt>(evidence, "Receipt");
  if (previous && previous.host !== site.host) fail(`The receipt belongs to ${previous.host}`, `Der Beleg gehört zu ${previous.host}`);
  const owned = new Set(previous?.files.map(file => file.path));
  const protectedPaths = new Set([".git", "cname", "readme.md", applied.receipt.toLowerCase()]);
  const checked = new Set<string>();
  for (const file of previous?.files ?? []) {
    const key = file.path.normalize("NFC").toLowerCase(), parts = key.split("/");
    if (protectedPaths.has(parts[0]!) || parts.some(part => !part || part === "." || part === "..") || checked.has(key) || file.bytes < 0) fail(`Invalid checkout receipt path: ${file.path}`, `Ungültiger Belegpfad: ${file.path}`);
    checked.add(key);
  }
  if (input.baseline && !owned.has("index.html")) fail("A baseline must identify the active entry page", "Eine Ausgangsbasis muss die aktive Startseite identifizieren");
  if (receiptStatus) owned.add(applied.receipt);
  const deployedRelease = input.deployedRelease ?? previous?.deployedRelease;
  if (deployedRelease !== undefined && (!site.versioned || !/^[a-f0-9]{12}$/u.test(deployedRelease) || ![...owned].some(path => path.startsWith(`r/${deployedRelease}/`)))) {
    fail("The deployed release is missing from the checkout receipt", "Die bereitgestellte Veröffentlichung fehlt im Beleg der Arbeitskopie");
  }
  const built = await sourceFiles(source, applied, site.omit ?? [], site.versioned !== undefined, input.signal);
  if (!built.includes("index.html")) fail("The build has no index.html", "Dem Build fehlt index.html");
  const manifest: StaticSiteManifest | undefined = built.includes("semio-site.json")
    ? JSON.parse(await readFile(join(source, "semio-site.json"), "utf8")) : undefined;
  const release = site.versioned ? manifest?.release : undefined;
  if ((site.versioned || previous?.release) && (!release || !/^[a-f0-9]{12}$/u.test(release) || !built.includes(`r/${release}/semio-boot.js`))) fail("The build has no versioned release", "Dem Build fehlt eine versionierte Veröffentlichung");
  if (site.requiredFiles?.length) {
    const stable = site.versioned && staticSiteStableRootsV1(site.versioned);
    const available = new Set([...built, ...(manifest?.files.map(file => decodeURIComponent(file.path.slice(1))) ?? [])]);
    const missing = site.requiredFiles.map(file => typeof file === "string" ? [file] : file).filter(group => !group.some(path => {
      const location = site.versioned && (staticSitePathIsReleasedV1(path, site.versioned) || !stable?.has(path.split("/", 1)[0]!)) ? `r/${release}/${path}` : path;
      return available.has(location);
    }));
    if (missing.length) {
      const list = (or: string) => missing.map(group => group.join(or)).join(", ");
      fail(`Publication is missing required build inputs: ${list(" or ")}`, `Der Veröffentlichung fehlen erforderliche Build-Eingaben: ${list(" oder ")}`);
    }
  }
  if (built.includes("CNAME") && (await readFile(join(source, "CNAME"), "utf8")).trim() !== site.host) fail("The build was made for another host", "Der Build wurde für einen anderen Host erstellt");
  if (built.some(path => path === "README.md" || path === OG_IMAGE)) fail("The build ships a reserved file", "Der Build enthält eine reservierte Datei");
  const index = staticSiteHtml(await readFile(join(source, "index.html"), "utf8"), site), encode = (text: string) => new TextEncoder().encode(text);
  const generated = new Map<string, Uint8Array>([["index.html", encode(index)], ["404.html", encode(notFoundAppPageV1(index))], [".nojekyll", new Uint8Array()], [OG_IMAGE, input.image]]);
  const paths = [...new Set([...built.filter(path => path !== "CNAME"), ...generated.keys()])].sort();
  assertStaticSiteInstallationPathsV1(target, [...paths, ...(previous?.files.map(file => file.path) ?? []), applied.receipt], applied.maximumPathUnits);
  const installation = input.dryRun ? undefined : await prepareStaticSiteInstallationV1(target);
  const work = installation?.work ?? await mkdtemp(join(tmpdir(), "static-site-plan-"));
  const staged = installation?.staged ?? join(work, "new"), files: StaticSiteReceipt["files"][number][] = [], written: string[] = [];
  let applying = false;
  try {
    let total = 0;
    const retained = new Map<string, StaticSiteReceipt["files"][number]>();
    for (const file of previous?.files ?? []) {
      input.signal?.throwIfAborted();
      const previousRelease = [previous?.release, deployedRelease].some(id => id !== undefined && file.path.startsWith(`r/${id}/`));
      const stable = site.versioned?.stableRoots.some(root => file.path.startsWith(root + "/"));
      if (!release || (!previousRelease && !stable)) continue;
      retained.set(file.path, file);
      total += file.bytes;
    }
    const packed = await packedFindings(source, built, manifest, input.forbiddenWords ?? [], applied, input);
    const findings = packed.findings;
    for (const [done, path] of paths.entries()) {
      input.signal?.throwIfAborted();
      const bytes = generated.get(path) ?? await readFile(platformPath(source, path), { signal: input.signal });
      const sha256 = createHash("sha256").update(bytes).digest("hex"), carried = retained.get(path);
      if (carried && carried.sha256 !== sha256) fail(`A file at a stable URL changed: ${path}`, `Eine Datei unter einer stabilen URL wurde geändert: ${path}`);
      if (!carried) total += bytes.length;
      if (platformPath(target, path).length > applied.maximumPathUnits) fail(`Path exceeds ${applied.maximumPathUnits} characters: ${path}`, `Pfad länger als ${applied.maximumPathUnits} Zeichen: ${path}`);
      if (bytes.length >= applied.maximumFileBytes) findings.push(`${path}: file-size: ${bytes.length}`);
      if (total >= applied.maximumTotalBytes) fail(`The site reaches ${applied.maximumTotalBytes} bytes`, `Die Seite erreicht ${applied.maximumTotalBytes} Bytes`);
      const verifiedPart = packed.parts.get(path);
      const partDigest = verifiedPart ? staticSitePartDigestV1("/" + path) : undefined;
      const partUnchanged = verifiedPart !== undefined && partDigest === verifiedPart.sha256 && bytes.length === verifiedPart.bytes && sha256 === verifiedPart.sha256;
      if (verifiedPart && !partUnchanged) findings.push(`${path}: parts: changed after verification`);
      const compressedCore = isCompressedBrowserCore(path);
      const decoded = compressedCore ? await decompressGzip(bytes, { maxOutputLength: applied.maximumTotalBytes }).catch(() => undefined) : undefined;
      const deflate = compressedCore ? decoded ? await canonicalGzipDeflateRanges(bytes, applied.maximumTotalBytes) : undefined : partUnchanged ? verifiedPart?.deflate : undefined;
      input.signal?.throwIfAborted();
      const contentFindings = deflate ? staticSiteFindingsOutside(bytes, deflate, input.forbiddenWords ?? [], applied) : staticSiteFindings(bytes, input.forbiddenWords, applied);
      findings.push(...contentFindings.map(finding => `${path}: ${finding}`), ...staticSiteFindings(encode(path), input.forbiddenWords, applied).map(finding => `${path}: ${finding}`));
      if (compressedCore) {
        if (decoded) findings.push(...staticSiteFindings(decoded, input.forbiddenWords, applied).map(finding => `${path}: ${finding}`));
        else findings.push(`${path}: compressed-core: invalid or exceeds the decoded size limit`);
      }
      if (!owned.has(path) && await exists(platformPath(target, path))) findings.push(`${path}: foreign-file: not written by an earlier publication`);
      if (!carried) {
        await mkdir(dirname(platformPath(staged, path)), { recursive: true });
        await writeFile(platformPath(staged, path), bytes, { signal: input.signal });
        written.push(path);
      }
      files.push({ path, bytes: bytes.length, sha256 });
      input.progress?.({ phase: "stage", done: done + 1, total: paths.length, path });
    }
    if (findings.length) fail(`Publication refused:\n${findings.join("\n")}`, `Veröffentlichung verweigert (${findings.length} Befunde)`);
    const builtPaths = new Set(paths);
    files.push(...Array.from(retained.values()).filter(file => !builtPaths.has(file.path)));
    files.sort((a, b) => a.path < b.path ? -1 : Number(a.path > b.path));
    const receipt = requireDefinition<StaticSiteReceipt>({ version: 1, host: site.host, ...(release ? { release } : {}), ...(deployedRelease ? { deployedRelease } : {}), files }, "Receipt");
    if (input.verifiedPreview !== undefined) {
      const { scope } = input.verifiedPreview;
      const verified = requireDefinition<StaticSiteReceipt>(input.verifiedPreview.receipt, "Receipt");
      const expected = new Set(verified.files.map(file => file.path));
      const actual = new Map(files.map(file => [file.path, file]));
      const deploymentDiffers = scope === "publication"
        ? verified.deployedRelease !== deployedRelease || expected.size !== actual.size
        : verified.deployedRelease !== undefined && verified.deployedRelease !== deployedRelease;
      if (verified.host !== site.host || verified.release !== release || deploymentDiffers ||
        expected.size !== verified.files.length || paths.some(path => !expected.has(path)) || verified.files.some(file => {
          const current = actual.get(file.path);
          return current?.sha256 !== file.sha256 || current.bytes !== file.bytes;
        })) fail("Verified package changed after preview", "Das geprüfte Paket wurde nach der Vorschau geändert");
    }
    const verifiedDirectories = new Set([target]);
    for (const file of previous?.files ?? []) {
      input.signal?.throwIfAborted();
      const current = platformPath(target, file.path);
      for (let parent = dirname(current); !verifiedDirectories.has(parent); parent = dirname(parent)) {
        const status = await exists(parent);
        if (status && !status.isDirectory()) fail(`A checkout directory changed: ${parent}`, `Ein Verzeichnis der Arbeitskopie wurde geändert: ${parent}`);
        verifiedDirectories.add(parent);
      }
      const status = await lstat(current).catch((error: NodeJS.ErrnoException) => {
        if (error.code === "ENOENT") return undefined;
        throw error;
      });
      if (!status) {
        if (input.baseline || retained.has(file.path)) fail(`A retained file is missing: ${file.path}`, `Eine beibehaltene Datei fehlt: ${file.path}`);
        continue;
      }
      const bytes = status.isFile() && status.size === file.bytes ? await readFile(current, { signal: input.signal }) : undefined;
      if (!bytes || bytes.length !== file.bytes || createHash("sha256").update(bytes).digest("hex") !== file.sha256) {
        fail(`A previously published file changed: ${file.path}`, `Eine zuvor veröffentlichte Datei wurde geändert: ${file.path}`);
      }
      if (bytes && input.dryRun && input.inspectPreview && retained.has(file.path)) {
        await mkdir(dirname(platformPath(staged, file.path)), { recursive: true });
        await writeFile(platformPath(staged, file.path), bytes, { signal: input.signal });
      }
    }
    const published = new Set(files.map(file => file.path));
    const before = new Map(previous?.files.map(file => [file.path, file.sha256]));
    input.changes?.({
      write: files.filter(file => !before.has(file.path)).map(file => file.path),
      replace: files.filter(file => before.has(file.path) && before.get(file.path) !== file.sha256).map(file => file.path),
      remove: [...before.keys()].filter(path => !published.has(path)).sort(),
      unchanged: files.filter(file => before.get(file.path) === file.sha256).map(file => file.path),
    });
    if (input.dryRun) {
      input.signal?.throwIfAborted();
      await input.inspectPreview?.(staged, receipt);
      input.signal?.throwIfAborted();
      await rm(work, { recursive: true, force: true });
      return receipt;
    }
    await writeFile(join(staged, applied.receipt), `${JSON.stringify(receipt, null, 1)}\n`);
    applying = true;
    await installPreparedStaticSiteV1(target, { remove: [...owned].filter(path => !retained.has(path)), add: [...written.filter(path => path !== "index.html"), applied.receipt, "index.html"] }, {
      signal: input.signal,
      progress: (done, total, path) => input.progress?.({ phase: "apply", done, total, path }),
    });
    return receipt;
  } catch (error) {
    if (applying) await recoverStaticSite(target);
    else await rm(work, { recursive: true, force: true });
    throw error;
  }
}
