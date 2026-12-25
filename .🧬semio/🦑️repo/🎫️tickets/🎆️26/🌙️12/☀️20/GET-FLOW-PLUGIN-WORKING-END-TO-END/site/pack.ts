/** 📦️ Turns a finished release distribution into the folder a static host serves: `repo <this file> <dist> <output> --site <site.json> --license <file> --modules <node_modules> [--notice-file <file>]…`. */
import { createHash } from "node:crypto";
import { cpSync, existsSync, lstatSync, mkdirSync, readdirSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import { gzipSync } from "node:zlib";

const PART_BYTES = 20 * 1024 * 1024;
const SPLIT_ABOVE = 20 * 1024 * 1024;
const [source, output] = process.argv.slice(2, 4).map((path) => resolve(path));
const option = (name: string, fallback: string): string => { const at = process.argv.indexOf(name); return at < 0 ? fallback : process.argv[at + 1]!; };
if (!source || !output || !existsSync(join(source, "index.html"))) throw new Error("pack <dist with index.html> <new output folder>");
if (existsSync(output)) throw new Error(`Output folder exists already: ${output}`);
if ((output + sep).startsWith(source + sep)) throw new Error("The output folder must not lie inside the distribution");
const siteFile = resolve(option("--site", ""));
const config: { plugin: string; name: string; title: string; host: string; description: { en: string; de: string }; icon: string; readme: string; packages: string[] } = JSON.parse(readFileSync(siteFile, "utf8"));
const beside = (name: string): string => resolve(dirname(siteFile), name);
const escaped = (value: string): string => value.replace(/[&<>"]/gu, (character) => `&#${character.charCodeAt(0)};`);

/** 🚶️ Lists the regular files below one folder; links are refused because a static host would not follow them. */
function files(root: string): string[] {
  return readdirSync(root).flatMap((name) => {
    const path = join(root, name), stat = lstatSync(path);
    if (stat.isSymbolicLink()) throw new Error(`Symbolic link in distribution: ${path}`);
    return stat.isDirectory() ? files(path) : [path];
  });
}

const urlPath = (root: string, path: string): string => "/" + relative(root, path).split(sep).map(encodeURIComponent).join("/");
cpSync(source, output, { recursive: true });

const split: { path: string; type: string; bytes: number; sha256: string; parts: { path: string; bytes: number }[] }[] = [];
mkdirSync(join(output, "semio-parts"), { recursive: true });
for (const path of files(output)) {
  const size = lstatSync(path).size;
  if (size <= SPLIT_ABOVE || !path.endsWith(".wasm")) continue;
  const raw = readFileSync(path), digest = createHash("sha256").update(raw).digest("hex"), packed = gzipSync(raw, { level: 9 }), parts = [];
  for (let at = 0, index = 0; at < packed.length; at += PART_BYTES, index++) {
    const slice = packed.subarray(at, at + PART_BYTES), name = `${createHash("sha256").update(slice).digest("hex").slice(0, 16)}-${index}.gzpart`;
    writeFileSync(join(output, "semio-parts", name), slice);
    parts.push({ path: `/semio-parts/${name}`, bytes: slice.length });
  }
  split.push({ path: urlPath(output, path), type: "application/wasm", bytes: raw.length, sha256: digest, parts });
  rmSync(path);
}

const title = escaped(config.title);
const description = escaped(`${config.description.en} · ${config.description.de}`);
const noscript = `<noscript><p lang="en">${escaped(config.name)} needs JavaScript.</p><p lang="de">${escaped(config.name)} braucht JavaScript.</p></noscript>`;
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
  html = html.replace("</body>", `${noscript}<script src="/semio-routes.js"></script><script type="module" src="/semio-boot.js"></script></body>`);
  writeFileSync(join(output, name), html);
}
if (entries.length === 0) throw new Error("No module entry script found in the distribution pages");
if (!existsSync(join(output, "404.html"))) cpSync(join(output, "index.html"), join(output, "404.html"));

const site = { name: config.name, files: split, entries };
const here = decodeURIComponent(dirname(new URL(import.meta.url).pathname));
const version = createHash("sha256").update(JSON.stringify(site)).digest("hex").slice(0, 16);
const template = (name: string): string => readFileSync(join(here, name), "utf8").replace("/*SITE*/null", () => JSON.stringify(site));
const routes = template("routes.js");
for (const path of files(output)) if (/\.m?js$/u.test(path)) writeFileSync(path, `${routes}${readFileSync(path, "utf8")}`);
writeFileSync(join(output, "semio-routes.js"), routes);
writeFileSync(join(output, "semio-boot.js"), `${routes}${template("boot.js")}`);
writeFileSync(join(output, "semio-site.json"), `${JSON.stringify(site)}\n`);
writeFileSync(join(output, ".nojekyll"), "");
cpSync(beside(config.icon), join(output, "semio-icon.svg"));
writeFileSync(join(output, "robots.txt"), "User-agent: *\nAllow: /\nDisallow: /semio-parts/\n");
const options = (name: string): string[] => process.argv.flatMap((value, at) => (value === name ? [process.argv[at + 1]!] : []));

/** 🔎️ The installed folder of a package as Node resolves it from the folder that depends on it. */
function installed(from: string, modules: string, name: string): string {
  for (let folder = from; folder !== dirname(folder); folder = dirname(folder)) {
    const candidate = join(folder, "node_modules", ...name.split("/"));
    if (existsSync(join(candidate, "package.json"))) return realpathSync(candidate);
  }
  return realpathSync(join(modules, ...name.split("/")));
}

/** ⚖️ The licence text of every named runtime package and of each package it depends on, read from the installed modules. */
function notices(modules: string, names: string[]): string {
  const seen = new Map<string, string>(), queue = names.map((name) => ({ name, from: dirname(modules) }));
  while (queue.length) {
    const { name, from } = queue.shift()!;
    const folder = installed(from, modules, name);
    const manifest = JSON.parse(readFileSync(join(folder, "package.json"), "utf8"));
    const key = `${name}@${manifest.version}`;
    if (seen.has(key)) continue;
    const text = readdirSync(folder).filter((file) => /^(licen[cs]e|notice|copying)/iu.test(file)).map((file) => readFileSync(join(folder, file), "utf8").trim()).join("\n\n");
    seen.set(key, `## ${name} ${manifest.version} (${typeof manifest.license === "string" ? manifest.license : "see text"})\n\n${text || "The package ships no licence file."}\n`);
    queue.push(...Object.keys(manifest.dependencies ?? {}).map((dependency) => ({ name: dependency, from: folder })));
  }
  return [...seen.keys()].sort().map((key) => seen.get(key)!).join("\n");
}

const modules = option("--modules", ""), license = option("--license", "");
if (!modules || !config.packages.length || !license) throw new Error("A published site needs --license, --modules and packages in the site file");
cpSync(resolve(license), join(output, "LICENSE.md"));
writeFileSync(join(output, "NOTICE.txt"), ["Third-party software and fonts in this website. The website itself is under the licence in LICENSE.md.\n", notices(resolve(modules), config.packages), ...options("--notice-file").map((file) => readFileSync(resolve(file), "utf8"))].join("\n"));
writeFileSync(join(output, "README.md"), readFileSync(beside(config.readme), "utf8").replaceAll("{host}", config.host));
writeFileSync(join(output, "CNAME"), `${config.host}\n`);
console.log(JSON.stringify({ output, version, entries, split: split.map((row) => ({ path: row.path, bytes: row.bytes, packed: row.parts.reduce((sum, part) => sum + part.bytes, 0), parts: row.parts.length })) }, null, 2));
