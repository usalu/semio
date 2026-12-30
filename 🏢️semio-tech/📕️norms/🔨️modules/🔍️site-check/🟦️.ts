/** 🔍️ The publication check of the norms site: every way a built site directory cannot be served as static files from one host.
 * @see ../../🧬️schema/🔣️.json */
import { lstatSync, readdirSync, readFileSync, realpathSync } from "node:fs";
import { basename, dirname, join, posix, resolve } from "node:path";
import ts from "typescript";
import schema from "../../🧬️schema/🔣️.json" with { type: "json" };
import { NORMS_MODULES_ROUTE, NORMS_SITE_CATALOG_PATH, parseNormsSiteCatalogV1 } from "../🧾️site-catalog/🟦️.ts";

export const NORMS_SITE_POLICY = schema.definitions.Policy.const;
export type NormsSiteLimits = Readonly<{ host: string; fileLimitBytes: number; siteLimitBytes: number; requiredFiles: readonly string[] }>;

/** 🔒️ Resolves the resource shared by the generated site's readers and writer. */
export function normsSiteResourceV1(output: string): string {
  const absolute = resolve(output);
  return `norms-site:${join(realpathSync(dirname(absolute)), basename(absolute))}`;
}

/** ⛔️ Prints the publication findings and refuses an incomplete candidate. */
export function requireNormsSiteV1(directory: string): void {
  const findings = normsSiteFindings(directory);
  for (const finding of findings) console.error(finding);
  if (findings.length) throw Error(`${findings.length} findings; ${directory} must not be published`);
}

const HTML_REFERENCE = /<(?:script|link(?![^>]*\brel\s*=\s*["']canonical["'])|img|source|iframe)\b[^>]*?\s(?:src|href)\s*=\s*["']([^"']+)["']/giu;
const CSS_REFERENCE = /(?:url\(\s*["']?|@import\s+["'])([^"')\s]+)/giu;
const SIBLING_HOST = /(?:https?:|wss?:)\/\/((?:[a-z0-9-]+\.)*semio-tech\.com)/giu;

const LOCAL_TRACES = [".cache/", "/Users/", "file:///"] as const;

/** 🧳️ The findings of one script or data file that still points at the machine that built it, or imports what the site does not hold. */
function moduleFindings(files: ReadonlyMap<string, number>, file: string, text: string): string[] {
  const findings: string[] = LOCAL_TRACES.filter((trace) => text.includes(trace)).map((trace) => `${file}: holds ${trace}`);
  if (file.endsWith(".json")) return findings;
  for (const specifier of new Set(ts.preProcessFile(text, true, false).importedFiles.map((imported) => imported.fileName))) {
    if (/^(?:data:|blob:)/iu.test(specifier)) continue;
    if (!/^(?:\.{0,2}\/)/u.test(specifier)) findings.push(`${file}: unresolved import ${specifier}`);
    else findings.push(...referenceFindings(files, file, specifier));
  }
  return findings;
}

/** 🌲️ Indexes regular files below the physical site without following links. */
function filesBelow(directory: string, findings: string[]): ReadonlyMap<string, number> {
  const files = new Map<string, number>();
  const walk = (relativePath: string): void => {
    for (const entry of readdirSync(join(directory, relativePath), { withFileTypes: true })) {
      if (!relativePath && entry.name === ".git") continue;
      const file = posix.join(relativePath, entry.name), facts = lstatSync(join(directory, file));
      if (facts.isDirectory()) walk(file);
      else if (facts.isFile()) files.set(file, facts.size);
      else findings.push(`${file}: not a regular file`);
    }
  };
  if (!lstatSync(directory).isDirectory()) findings.push("site: not a physical directory");
  else walk("");
  return files;
}

/** 🔗️ The findings of one reference of one document: a foreign host, or a local target that is not published. */
function referenceFindings(files: ReadonlyMap<string, number>, file: string, reference: string): string[] {
  if (/^(?:data:|blob:|#|about:)/iu.test(reference)) return [];
  if (/^(?:[a-z][a-z0-9+.-]*:|\/\/)/iu.test(reference)) return [`${file}: loads from another host: ${reference}`];
  let path: string;
  try { path = decodeURIComponent(reference.split(/[?#]/u)[0]!); }
  catch { return [`${file}: invalid resource URL ${reference}`]; }
  if (path === "") return [];
  const target = path.startsWith("/") ? posix.normalize(path.slice(1)) : posix.join(posix.dirname(file), path);
  const fileTarget = path.endsWith("/") ? posix.join(target, "index.html") : target;
  return files.has(fileTarget) ? [] : [`${file}: missing ${reference}`];
}

/** 🔎️ Every finding of a built site, empty exactly when it may be published. */
export function normsSiteFindings(directory: string, limits: NormsSiteLimits = NORMS_SITE_POLICY): readonly string[] {
  const findings: string[] = [], files = filesBelow(directory, findings);
  for (const required of limits.requiredFiles) if (!files.has(required)) findings.push(`missing ${required}`);
  let total = 0;
  for (const file of [...files.keys()].sort()) {
    const path = join(directory, file), bytes = files.get(file)!;
    total += bytes;
    if (bytes >= limits.fileLimitBytes) {
      findings.push(`${file}: ${bytes} bytes, limit ${limits.fileLimitBytes}`);
      continue;
    }
    const references = file.endsWith(".html") ? HTML_REFERENCE : file.endsWith(".css") ? CSS_REFERENCE : undefined;
    const script = /\.[cm]?js$/u.test(file);
    if (!references && !script && !file.endsWith(".json")) continue;
    const text = readFileSync(path, "utf8");
    if (script || file.endsWith(".json")) findings.push(...moduleFindings(files, file, text));
    if (references) for (const match of text.matchAll(references)) findings.push(...referenceFindings(files, file, match[1]!));
    for (const host of new Set([...text.matchAll(SIBLING_HOST)].map((match) => match[1]!.toLowerCase()))) if (host !== limits.host && !host.startsWith("json.schemas.") && !host.startsWith("schemas.")) findings.push(`${file}: names the other host ${host}`);
  }
  if (total >= limits.siteLimitBytes) findings.push(`site: ${total} bytes, limit ${limits.siteLimitBytes}`);
  if (files.has("CNAME") && files.get("CNAME")! < limits.fileLimitBytes && readFileSync(join(directory, "CNAME"), "utf8").trim() !== limits.host) findings.push(`CNAME: is not ${limits.host}`);
  const catalogBytes = files.get(NORMS_SITE_CATALOG_PATH);
  if (catalogBytes !== undefined && catalogBytes < limits.fileLimitBytes) {
    let catalog: ReturnType<typeof parseNormsSiteCatalogV1>;
    try { catalog = parseNormsSiteCatalogV1(JSON.parse(readFileSync(join(directory, NORMS_SITE_CATALOG_PATH), "utf8"))); }
    catch { return [...findings, `${NORMS_SITE_CATALOG_PATH}: invalid catalog`]; }
    for (const module of catalog.modules) {
      for (const file of module.files) if (files.get(posix.join(NORMS_MODULES_ROUTE, file.path)) !== file.bytes) findings.push(`${module.pluginId}: missing or changed ${file.path}`);
      const file = module.files[0]!, descriptor = posix.join(NORMS_MODULES_ROUTE, posix.dirname(file.path), "🔣️.json");
      try {
        if (!files.has(descriptor) || files.get(descriptor)! >= limits.fileLimitBytes) throw Error();
        const value = JSON.parse(readFileSync(join(directory, descriptor), "utf8"));
        if (value?.manifest?.pluginId !== module.pluginId) findings.push(`${module.pluginId}: descriptor identity mismatch for ${file.path}`);
      } catch { findings.push(`${module.pluginId}: missing or invalid descriptor for ${file.path}`); }
    }
  }
  return findings;
}
