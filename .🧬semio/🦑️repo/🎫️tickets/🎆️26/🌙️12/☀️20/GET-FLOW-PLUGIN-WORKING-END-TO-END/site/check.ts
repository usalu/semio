/** ✅️ Checks a finished site folder before it is committed: `repo <this file> <folder> [--site <site.json>] [--forbid <word>]…`. Exits 1 on any error. */
import { createHash } from "node:crypto";
import { existsSync, lstatSync, readdirSync, readFileSync } from "node:fs";
import { extname, join, relative, resolve, sep } from "node:path";
import { gunzipSync } from "node:zlib";

const root = resolve(process.argv[2] ?? ".");
const values = (name: string): string[] => process.argv.flatMap((value, at) => (value === name ? [process.argv[at + 1]!] : []));
const site = values("--site")[0], forbidden = values("--forbid");
const host: string | undefined = site ? JSON.parse(readFileSync(site, "utf8")).host : undefined;
const errors: string[] = [], warnings: string[] = [], hosts = new Map<string, number>(), routes = new Set<string>();
const LOCAL_ROUTES = /^\/(semio-(backbone|blob|parts)(\/|$)|semio-(boot|routes|icon|site)(\.(js|svg|json))?$)/u;
const TEXT = new Set([".html", ".js", ".mjs", ".css", ".json", ".txt", ".md", ".svg", ".semio", ".wasm"]);
const PATHS = /\/Users\/[A-Za-z0-9._-]+|\/home\/[a-z_][A-Za-z0-9._-]*\/|\/private\/(tmp|var)\/|[A-Z]:\\Users\\|file:\/\/\/[A-Za-z]/u;
const SECRETS = /-----BEGIN [A-Z ]*PRIVATE KEY-----|ssh-ed25519 AAAA|\bgh[pousr]_[A-Za-z0-9]{30,}|\bAKIA[0-9A-Z]{16}\b|\bsk-[A-Za-z0-9_-]{32,}/u;
const LOCAL = /(https?|wss?):\/\/(localhost|127\.0\.0\.1|0\.0\.0\.0|\[::1\])(:\d+)?[^\s"'`)]*/gu;

/** 🚶️ Lists files with their sizes, skipping the repository folder and refusing links. */
function files(folder: string): { path: string; bytes: number }[] {
  return readdirSync(folder).flatMap((name) => {
    if (folder === root && name === ".git") return [];
    const path = join(folder, name), stat = lstatSync(path);
    if (stat.isSymbolicLink()) { errors.push(`symbolic link: ${relative(root, path)}`); return []; }
    return stat.isDirectory() ? files(path) : [{ path, bytes: stat.size }];
  });
}

/** 🧪️ Scans one decoded content for local paths, secrets, local addresses, source maps and other hosts. */
function scan(label: string, content: string, markup: boolean): void {
  const path = PATHS.exec(content), secret = SECRETS.exec(content);
  if (path) errors.push(`${label}: local path "${content.slice(path.index, path.index + 60).replace(/\s+/gu, " ")}"`);
  if (secret) errors.push(`${label}: looks like a secret (${secret[0].slice(0, 12)}…)`);
  for (const word of forbidden) if (new RegExp(`(?<![A-Za-z])${word.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&")}(?![A-Za-z])`, "iu").test(content)) errors.push(`${label}: forbidden word number ${forbidden.indexOf(word) + 1}`);
  for (const match of content.matchAll(LOCAL)) warnings.push(`${label}: local address ${match[0].slice(0, 60)}`);
  if (markup) for (const match of content.matchAll(/(?:https?|wss?):\/\/([A-Za-z0-9.-]+\.[a-z]{2,})/gu)) hosts.set(match[1]!, (hosts.get(match[1]!) ?? 0) + 1);
  if (/\/\/[#@] sourceMappingURL=(?!data:)/u.test(content)) errors.push(`${label}: references a source map`);
  if (markup) for (const match of content.matchAll(/["'`](\/(?:semio-[a-z-]+|_{1,2}semio)(?:\/[A-Za-z0-9_./-]*)?)/gu)) routes.add(match[1]!);
}

const all = files(root);
const built = new Set<string>();
const total = all.reduce((sum, row) => sum + row.bytes, 0);
for (const { path, bytes } of all) {
  const name = relative(root, path).split(sep).join("/");
  if (bytes >= 100_000_000) errors.push(`${name}: ${bytes} bytes, the host refuses 100 MB`);
  else if (bytes >= 50_000_000) warnings.push(`${name}: ${bytes} bytes, above 50 MB`);
  if (name.endsWith(".map")) errors.push(`${name}: source map`);
  if (name.endsWith(".wasm") && bytes > 20 * 1024 * 1024) errors.push(`${name}: program file above 20 MB was not split`);
  if (name.startsWith("semio-parts/") && !name.slice(12).startsWith(createHash("sha256").update(readFileSync(path)).digest("hex").slice(0, 16))) errors.push(`${name}: content differs from its name`);
  if (name.length > 256) errors.push(`${name}: path longer than 256 characters`);
  if (TEXT.has(extname(name))) scan(name, readFileSync(path).toString("latin1"), extname(name) !== ".wasm");
  if (/\.m?js$/u.test(name)) for (const match of readFileSync(path, "utf8").matchAll(/VITE_(S_DATA_DIR|SEMIO_STATIC_SITE):\s*["'`]([^"'`]*)["'`]/gu)) built.add(`${match[1]}=${match[2]}`);
}
if (total >= 1_000_000_000) errors.push(`site is ${total} bytes, above 1 GB`);
else if (total >= 200_000_000) warnings.push(`site is ${total} bytes, above 200 MB`);

if (!built.has("S_DATA_DIR=/semio") || built.has("S_DATA_DIR=")) errors.push("built without the data folder /semio: a reload would lose every document");
if (!built.has("SEMIO_STATIC_SITE=1") || built.has("SEMIO_STATIC_SITE=")) errors.push("built without the static site switch");
for (const name of ["index.html", "404.html", ".nojekyll", "semio-site.json", "semio-icon.svg", "semio-routes.js", "semio-boot.js", "README.md", "NOTICE.txt", "LICENSE.md"]) if (!existsSync(join(root, name))) errors.push(`missing ${name}`);
if (host && (!existsSync(join(root, "CNAME")) || readFileSync(join(root, "CNAME"), "utf8").trim() !== host)) errors.push(`CNAME is not ${host}`);

const local = (url: string): string => join(root, ...url.split(/[?#]/u)[0]!.replace(/^\//u, "").split("/").map(decodeURIComponent));
const split = existsSync(join(root, "semio-site.json")) ? JSON.parse(readFileSync(join(root, "semio-site.json"), "utf8")) : { files: [], entries: [] };
for (const entry of split.entries) if (!existsSync(local(entry))) errors.push(`entry missing: ${entry}`);
for (const file of split.files) {
  if (file.parts.some((part: { path: string }) => !existsSync(local(part.path)))) { errors.push(`parts missing for ${file.path}`); continue; }
  const raw = gunzipSync(Buffer.concat(file.parts.map((part: { path: string }) => readFileSync(local(part.path)))));
  if (createHash("sha256").update(raw).digest("hex") !== file.sha256 || raw.length !== file.bytes) errors.push(`parts do not join to ${file.path}`);
  scan(file.path, raw.toString("latin1"), false);
}
for (const { path } of all.filter((row) => row.path.endsWith(".html"))) {
  const page = new URL("/" + relative(root, path).split(sep).map(encodeURIComponent).join("/"), "https://site.invalid");
  for (const match of readFileSync(path, "utf8").matchAll(/<(?:script|link|img)\b[^>]*?\b(?:src|href)="([^"]+)"/gu)) {
    const url = match[1]!;
    if (/^(data:|#)/u.test(url)) continue;
    if (/^[a-z]+:|^\/\//u.test(url)) errors.push(`${relative(root, path)}: loads from another origin: ${url}`);
    else if (!existsSync(local(new URL(url, page).pathname))) errors.push(`${relative(root, path)}: missing ${url}`);
  }
}
for (const route of routes) if (!LOCAL_ROUTES.test(route)) warnings.push(`server address without a server here: ${route}`);
console.log(JSON.stringify({ files: all.length, bytes: total, largest: all.toSorted((a, b) => b.bytes - a.bytes).slice(0, 5).map((row) => [relative(root, row.path), row.bytes]), otherHostsNamed: [...hosts].sort((a, b) => b[1] - a[1]).slice(0, 30), errors: [...new Set(errors)], warnings: [...new Set(warnings)].slice(0, 200) }, null, 2));
process.exit(errors.length ? 1 : 0);
