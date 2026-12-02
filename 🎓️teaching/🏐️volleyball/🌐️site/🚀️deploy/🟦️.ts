/** 📦️ Validates and stages the public volleyball release outside the retained product store. */
import { copyFileSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, renameSync, rmSync } from "node:fs";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";

import { VOLLEYBALL_SITE_HOST } from "./🌐️host.ts";

/** 📂️ Lists public regular files and rejects links so the export cannot escape its artifact. */
function publicFiles(root: string, prefix = ""): string[] {
  return readdirSync(join(root, prefix), { withFileTypes: true }).sort((a, b) => a.name.localeCompare(b.name)).flatMap((entry) => {
    const path = prefix ? prefix + "/" + entry.name : entry.name;
    if (entry.isSymbolicLink()) throw Error(`Release artifact contains a link: ${path}`);
    if (entry.isDirectory()) return publicFiles(root, path);
    if (!entry.isFile()) throw Error(`Release artifact contains a non-file: ${path}`);
    return entry.name === ".semio-artifact.json" ? [] : [path];
  });
}

/** 🔎️ Checks host identity, static entry points and local document and manifest references. */
export function volleyballReleaseProblems(source: string): string[] {
  const files = publicFiles(source), set = new Set(files), problems: string[] = [];
  const required = ["index.html", "404.html", "CNAME", "robots.txt", "sitemap.xml", "manifest.webmanifest", "favicon.svg", "icon.svg", "_headers"];
  for (const name of required) if (!set.has(name)) problems.push(`Missing ${name}`);
  const read = (name: string) => readFileSync(join(source, name), "utf8");
  if (set.has("CNAME") && read("CNAME").trim() !== VOLLEYBALL_SITE_HOST) problems.push("CNAME names the wrong host");
  const checkReference = (reference: string) => {
    if ((!reference.startsWith("/") && !reference.startsWith("./")) || reference.startsWith("//")) { problems.push(`Not a local reference: ${reference}`); return; }
    let name: string;
    try { name = decodeURIComponent(reference.split(/[?#]/u, 1)[0]!).replace(/^\.?\//u, ""); } catch { problems.push(`Invalid encoded reference: ${reference}`); return; }
    if (!name || name.split("/").some((part) => part === "." || part === "..") || !set.has(name)) problems.push(`Missing referenced file: ${reference}`);
  };
  if (set.has("index.html")) {
    const html = read("index.html");
    if (set.has("404.html") && read("404.html") !== html) problems.push("404.html differs from index.html");
    if (!/<div\b[^>]*\bid=["']root["']/u.test(html)) problems.push("Missing application root");
    if (!new RegExp(`<link\\b(?=[^>]*\\brel=["']canonical["'])(?=[^>]*\\bhref=["']https://${VOLLEYBALL_SITE_HOST.replaceAll(".", "\\.")}/["'])[^>]*>`, "u").test(html)) problems.push("Missing canonical host");
    const references = [...html.matchAll(/<(script|link)\b[^>]*>/gu)];
    if (!references.some(([tag, kind]) => kind === "script" && /\btype=["']module["']/u.test(tag) && /\bsrc=/u.test(tag))) problems.push("Missing module entry");
    for (const [tag, kind] of references) {
      const attribute = kind === "script" ? /\bsrc=["']([^"']+)["']/u.exec(tag) : /\bhref=["']([^"']+)["']/u.exec(tag);
      const rel = /\srel=["']([^"']+)["']/iu.exec(tag)?.[1]?.toLowerCase().split(/\s+/u);
      const localDependency = kind === "script" || rel?.some(value => value === "stylesheet" || value === "modulepreload" || value === "manifest");
      if (attribute && (localDependency || !/^https:\/\//u.test(attribute[1]!))) checkReference(attribute[1]!);
    }
  }
  if (set.has("manifest.webmanifest")) {
    try {
      const manifest: unknown = JSON.parse(read("manifest.webmanifest"));
      if (!manifest || typeof manifest !== "object" || !("start_url" in manifest) || manifest.start_url !== "/" || !("icons" in manifest) || !Array.isArray(manifest.icons) || !manifest.icons.length) problems.push("Invalid application manifest");
      else for (const icon of manifest.icons) { if (!icon || typeof icon.src !== "string") problems.push("Invalid manifest icon"); else checkReference(icon.src); }
    } catch { problems.push("Invalid application manifest JSON"); }
  }
  return problems;
}

/** 🚚️ Validates before replacing a separate public export; cancellation is checked throughout the copy. */
export function stageVolleyballRelease(source: string, output: string, signal?: AbortSignal): void {
  const overlaps = (parent: string, child: string): boolean => { const path = relative(resolve(parent), resolve(child)); return !isAbsolute(path) && path !== ".." && !path.startsWith(`..${sep}`); };
  if (overlaps(source, output) || overlaps(output, source)) throw Error("Release staging must be separate from its source");
  signal?.throwIfAborted();
  for (let path = resolve(output); ; path = dirname(path)) {
    if (lstatSync(path, { throwIfNoEntry: false })?.isSymbolicLink()) throw Error("Release staging ancestry contains a link");
    if (dirname(path) === path) break;
  }
  const problems = volleyballReleaseProblems(source);
  if (problems.length) throw Error(`Invalid volleyball release:\n- ${problems.join("\n- ")}`);
  const files = publicFiles(source);
  signal?.throwIfAborted();
  mkdirSync(dirname(output), { recursive: true });
  const temporary = mkdtempSync(join(dirname(output), ".volleyball-release-"));
  const staged = join(temporary, "site"), backup = join(temporary, "previous");
  let moved = false, preserve = false;
  try {
    mkdirSync(staged);
    for (const file of files) { signal?.throwIfAborted(); mkdirSync(dirname(join(staged, file)), { recursive: true }); copyFileSync(join(source, file), join(staged, file)); }
    signal?.throwIfAborted();
    if (lstatSync(output, { throwIfNoEntry: false })) { renameSync(output, backup); moved = true; }
    try { renameSync(staged, output); } catch (error) { if (moved) { preserve = true; renameSync(backup, output); preserve = false; } throw error; }
  } finally { if (!preserve) rmSync(temporary, { recursive: true, force: true }); }
}
