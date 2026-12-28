/** 📦️ Turns a finished release distribution into the folder a static host serves: `repo <this file> <dist> <output> --license <file> --modules <node_modules> --packages <name,…> [--notice-file <file>]… [--source <source-offer.json>] [--title <text>] [--host <name>]`. */
import { createHash } from "node:crypto";
import { cpSync, existsSync, lstatSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import { limits, limitsPage, visitorNotes } from "./limits.ts";
import { assertPublishableSiteV1 } from "./release/optimization.ts";
import { gzipSync } from "node:zlib";

const PART_BYTES = 20 * 1024 * 1024;
const SPLIT_ABOVE = 20 * 1024 * 1024;
const [source, output] = process.argv.slice(2, 4).map((path) => resolve(path));
const option = (name: string, fallback: string): string => { const at = process.argv.indexOf(name); return at < 0 ? fallback : process.argv[at + 1]!; };
if (!source || !output || !existsSync(join(source, "index.html"))) throw new Error("pack <dist with index.html> <new output folder>");
if (existsSync(output)) throw new Error(`Output folder exists already: ${output}`);

/** 🚶️ Lists the regular files below one folder; links are refused because a static host would not follow them. */
function files(root: string): string[] {
  return readdirSync(root).flatMap((name) => {
    const path = join(root, name), stat = lstatSync(path);
    if (stat.isSymbolicLink()) throw new Error(`Symbolic link in distribution: ${path}`);
    return stat.isDirectory() ? files(path) : [path];
  });
}

const urlPath = (root: string, path: string): string => "/" + relative(root, path).split(sep).map(encodeURIComponent).join("/");
assertPublishableSiteV1(source, false);
cpSync(source, output, { recursive: true });

const split: { path: string; type: string; bytes: number; sha256: string; parts: { path: string; bytes: number }[] }[] = [];
mkdirSync(join(output, "semio-parts"), { recursive: true });
for (const path of files(output)) {
  const size = lstatSync(path).size;
  if (size <= SPLIT_ABOVE || !path.endsWith(".wasm")) continue;
  const raw = readFileSync(path), digest = createHash("sha256").update(raw).digest("hex"), packed = gzipSync(raw, { level: 9 }), parts = [];
  for (let at = 0, index = 0; at < packed.length; at += PART_BYTES, index++) {
    const slice = packed.subarray(at, at + PART_BYTES), name = `${digest.slice(0, 16)}-${index}.gzpart`;
    writeFileSync(join(output, "semio-parts", name), slice);
    parts.push({ path: `/semio-parts/${name}`, bytes: slice.length });
  }
  split.push({ path: urlPath(output, path), type: "application/wasm", bytes: raw.length, sha256: digest, parts });
  rmSync(path);
}

const title = option("--title", "semio raster");
const description = "Pixel editor in the browser · Pixel-Editor im Browser";
const entries: string[] = [];
for (const name of readdirSync(output).filter((file) => file.endsWith(".html"))) {
  let html = readFileSync(join(output, name), "utf8");
  const found: string[] = [];
  html = html.replace(/<script\b([^>]*)\bsrc="([^"]+)"([^>]*)><\/script>/gu, (tag, before: string, src: string, after: string) => {
    if (!/type="module"/u.test(before + after)) return tag;
    found.push(src.startsWith("/") ? src : "/" + src.replace(/^\.\//u, ""));
    return "";
  });
  if (found.length === 0) continue;
  for (const src of found) if (!entries.includes(src)) entries.push(src);
  html = html.replace(/<html\b[^>]*>/u, "<html>").replace(/<title>[\s\S]*?<\/title>/u, "").replace(/<meta name="description"[^>]*>/gu, "");
  if (!/rel="(?:shortcut )?icon"/u.test(html)) html = html.replace("</head>", `<link rel="icon" type="image/svg+xml" href="/semio-icon.svg"></head>`);
  html = html.replace("</head>", `<title>${title}</title><meta name="description" content="${description}"></head>`);
  html = html.replace("</body>", `<script src="/semio-routes.js"></script><script type="module" src="/semio-boot.js"></script></body>`);
  writeFileSync(join(output, name), html);
}
if (entries.length === 0) throw new Error("No module entry script found in the distribution pages");

const sourceFile = option("--source", "");
if (!sourceFile) throw new Error("A published site needs --source");
const offer = JSON.parse(readFileSync(resolve(sourceFile), "utf8")) as { url: string; licence: string };
const notes = visitorNotes(limits(dirname(resolve(option("--license", "")))));
const site = { files: split, entries, source: offer.url };
const here = decodeURIComponent(dirname(new URL(import.meta.url).pathname));
const version = createHash("sha256").update(JSON.stringify(site)).digest("hex").slice(0, 16);
const template = (name: string): string => readFileSync(join(here, name), "utf8").replace("/*SITE*/null", () => JSON.stringify(site));
const routes = template("routes.js");
for (const path of files(output)) if (/\.m?js$/u.test(path)) writeFileSync(path, `${routes}${readFileSync(path, "utf8")}`);
writeFileSync(join(output, "semio-routes.js"), routes);
writeFileSync(join(output, "semio-boot.js"), `${routes}${template("boot.js")}`);
writeFileSync(join(output, "semio-site.json"), `${JSON.stringify(site)}\n`);
writeFileSync(join(output, ".nojekyll"), "");
writeFileSync(join(output, "limits.html"), limitsPage(notes, title));
writeFileSync(join(output, "semio-icon.svg"), '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 4 4" shape-rendering="crispEdges"><path fill="#1f2933" d="M0 0h4v4H0z"/><path fill="#f5b700" d="M1 1h1v1H1z"/><path fill="#00a6a6" d="M2 1h1v1H2z"/><path fill="#d7263d" d="M1 2h1v1H1z"/><path fill="#fff" d="M2 2h1v1H2z"/></svg>\n');
writeFileSync(join(output, "robots.txt"), "User-agent: *\nAllow: /\nDisallow: /semio-parts/\n");
const options = (name: string): string[] => process.argv.flatMap((value, at) => (value === name ? [process.argv[at + 1]!] : []));

/** ⚖️ The licence text of every named runtime package and of each package it depends on, read from the installed modules. */
function notices(modules: string, names: string[]): string {
  const seen = new Map<string, string>(), queue = [...names];
  while (queue.length) {
    const name = queue.shift()!;
    if (seen.has(name)) continue;
    const folder = join(modules, ...name.split("/"));
    const manifest = JSON.parse(readFileSync(join(folder, "package.json"), "utf8"));
    const text = readdirSync(folder).filter((file) => /^(licen[cs]e|notice|copying)/iu.test(file)).map((file) => readFileSync(join(folder, file), "utf8").trim()).join("\n\n");
    seen.set(name, `## ${name} ${manifest.version} (${typeof manifest.license === "string" ? manifest.license : "see text"})\n\n${text || "The package ships no licence file."}\n`);
    queue.push(...Object.keys(manifest.dependencies ?? {}));
  }
  return [...seen.keys()].sort().map((name) => seen.get(name)!).join("\n");
}

const modules = option("--modules", ""), packages = option("--packages", "").split(",").filter(Boolean), license = option("--license", "");
if (!modules || !packages.length || !license) throw new Error("A published site needs --license, --modules and --packages");
cpSync(resolve(license), join(output, "LICENSE.md"));
writeFileSync(join(output, "NOTICE.txt"), ["Third-party software and fonts in this website. The website itself is under the licence in LICENSE.md.\n", notices(resolve(modules), packages), ...options("--notice-file").map((file) => readFileSync(resolve(file), "utf8"))].join("\n"));
writeFileSync(join(output, "README.md"), `# semio raster, static website

A pixel editor that runs entirely in the browser. There is no server: documents and images are kept in this browser's storage, and "Export Document" or "Export PNG" save copies as files.

## Source code · Quellcode

Source code (${offer.licence}): <${offer.url}>

Quellcode (${offer.licence}): <${offer.url}>

## Deploy

1. Commit every file of this folder, including \`.nojekyll\` and \`CNAME\`, to the branch that GitHub Pages serves.
2. In the repository settings, under Pages, publish from that branch and its root folder, and enforce HTTPS.
3. The site must be served from the root path of its domain.

## How it was made

A release build of the editor, packed for static hosting: program files above 20 MB are gzip-compressed and split into \`semio-parts/\`, which the page puts together again in the browser. Do not edit the files by hand; make a new build instead. Licences: \`LICENSE.md\` and \`NOTICE.txt\`.

## What visitors should know

${notes.en.map((line) => `- ${line}`).join("\n")}

## Was Besucher wissen sollten

${notes.de.map((line) => `- ${line}`).join("\n")}
`);
const host = option("--host", "");
if (host) writeFileSync(join(output, "CNAME"), `${host}\n`);
console.log(JSON.stringify({ output, version, entries, split: split.map((row) => ({ path: row.path, bytes: row.bytes, packed: row.parts.reduce((sum, part) => sum + part.bytes, 0), parts: row.parts.length })) }, null, 2));
