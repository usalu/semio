/** ✅️ Checks a finished site folder before it is copied anywhere: `repo <this file> <folder> [--host <name>] [--forbid <word>]… [--components <build folder>] [--inventory <inventory.json>]`. Exits 1 on any error: private values, broken files, build records that do not name the program beside them, and shipped crates or fonts without a notice.
 * Private values are never written here: the user name, home folder and machine name are read from the running system, further words from `SITE_CHECK_PRIVATE` (comma or newline separated). The public addresses of third-party authors that their licence texts and font tables carry are listed in `check-allowed.json`. */
import { createHash } from "node:crypto";
import { existsSync, lstatSync, readdirSync, readFileSync } from "node:fs";
import { homedir, hostname, userInfo } from "node:os";
import { extname, join, relative, resolve, sep } from "node:path";
import { brotliDecompressSync, gunzipSync, inflateSync } from "node:zlib";
import { siteEvidenceErrors } from "./release/evidence.ts";
import { siteNoticeErrors } from "./release/laws.ts";

const root = resolve(process.argv[2] ?? ".");
const values = (name: string): string[] => process.argv.flatMap((value, at) => (value === name ? [process.argv[at + 1]!] : []));
const host = values("--host")[0], forbidden = values("--forbid");
const errors: string[] = [], warnings: string[] = [], hosts = new Map<string, number>(), routes = new Set<string>();
const LOCAL_ROUTES = /^\/(semio-(backbone|blob|parts)(\/|$)|semio-(boot|routes|icon|site)(\.(js|svg|json))?$)/u;
const MARKUP = new Set([".html", ".js", ".mjs", ".css", ".json", ".txt", ".md", ".svg", ".semio"]);
/** 🔐️ The words that identify this machine and its user, plus the ones the environment names; matched whole, in any case. */
const PRIVATE = [...new Set([userInfo().username, process.env.USER, homedir(), hostname(), hostname().replace(/\..*$/u, ""), ...(process.env.SITE_CHECK_PRIVATE ?? "").split(/[,\n]/u)].map((word) => word?.trim() ?? "").filter((word) => word.length >= 3))];
const ALLOWED: { emails: string[] } = JSON.parse(readFileSync(new URL("./check-allowed.json", import.meta.url), "utf8"));
const bytewise = (text: string): string => Buffer.from(text, "utf8").toString("latin1");
const escaped = (text: string): string => text.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&");
const EMAIL = /(?<![A-Za-z0-9._%+-])[A-Za-z][A-Za-z0-9._%+-]*@(?:[A-Za-z0-9-]+\.)+(?:com|org|net|de|ch|at|io|dev|me|edu|gov|uk|fr|nl|it|es|se|no|jp|cn|ru|pl|cz|info|tech|app|ai|co|us|ca|au|nz|in|br|eu|be|dk|fi|local|lan)(?![A-Za-z0-9-])/giu;
const LAN = /(?<![0-9.])(?:192\.168|172\.(?:1[6-9]|2\d|3[01])|10\.\d{1,3})\.\d{1,3}\.\d{1,3}(?![0-9.])/u;
const SESSION = /\blocal_[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-/u;
const TICKET = new RegExp(`${bytewise("🎫️tickets")}|\\bticket \\d\\d/\\d\\d/\\d\\d/[A-Z0-9-]+`, "u");
const THIRD_PARTY = /\.(?:ttf|otf|woff2?)$|(?:^|\/)(?:NOTICE[^/]*|LICENSE[^/]*)$/iu;
const GIT = /ref: refs\/heads\/|\[remote "[A-Za-z0-9_-]+"\]|\[core\]\s+repositoryformatversion/u;
const PATHS = /\/Users\/[A-Za-z0-9._-]+|\/home\/[a-z_][A-Za-z0-9._-]*\/|\/private\/(tmp|var)\/|[A-Z]:\\Users\\|file:\/\/\/[A-Za-z]/u;
const SECRETS = /-----BEGIN [A-Z ]*PRIVATE KEY-----|ssh-ed25519 AAAA|\bgh[pousr]_[A-Za-z0-9]{30,}|\bAKIA[0-9A-Z]{16}\b|\bsk-[A-Za-z0-9_-]{32,}/u;
const LOCAL = /(https?|wss?):\/\/(localhost|127\.0\.0\.1|0\.0\.0\.0|\[::1\])(:\d+)?[^\s"'`)]*/gu;

/** 🚶️ Lists files with their sizes, skipping the repository folder and refusing links. */
function files(folder: string): { path: string; bytes: number }[] {
  return readdirSync(folder).flatMap((name) => {
    if (name === ".git") { errors.push(`git content: ${relative(root, join(folder, name))}`); return []; }
    const path = join(folder, name), stat = lstatSync(path);
    if (stat.isSymbolicLink()) { errors.push(`symbolic link: ${relative(root, path)}`); return []; }
    return stat.isDirectory() ? files(path) : [{ path, bytes: stat.size }];
  });
}

/** 🔤️ The UTF-16 text runs of a byte string, little and big endian, as plain text. */
function wide(content: string): string {
  return [...content.matchAll(/(?:[\x20-\x7e]\x00){4,}|(?:\x00[\x20-\x7e]){4,}/gu)].map((run) => run[0].replaceAll("\x00", "")).join("\n");
}

/** 🕵️ Finds what identifies a person, a machine, a network or the work folder in one byte content, also when it is written as UTF-16. */
function identity(label: string, content: string): void {
  for (const [encoding, text] of [["", content], [" (UTF-16)", wide(content)]] as const) {
    const path = PATHS.exec(text), lan = LAN.exec(text);
    if (path) errors.push(`${label}${encoding}: local path "${text.slice(path.index, path.index + 60).replace(/\s+/gu, " ")}"`);
    if (lan) errors.push(`${label}${encoding}: local network address`);
    if (SESSION.test(text)) errors.push(`${label}${encoding}: session id`);
    if (TICKET.test(text)) warnings.push(`${label}${encoding}: ticket id`);
    if (GIT.test(text)) errors.push(`${label}${encoding}: git content`);
    if (SECRETS.test(text)) errors.push(`${label}${encoding}: looks like a secret`);
    if (!THIRD_PARTY.test(label)) for (const match of text.matchAll(EMAIL)) if (!ALLOWED.emails.includes(match[0].toLowerCase())) { errors.push(`${label}${encoding}: e-mail address at offset ${match.index}`); break; }
    [...PRIVATE, ...forbidden].forEach((word, at) => { if (new RegExp(`(?<![A-Za-z])${escaped(bytewise(word))}(?![A-Za-z])`, "iu").test(text)) errors.push(`${label}${encoding}: private word number ${at + 1}`); });
  }
}

/** 📦️ Gives the content a container format hides from a byte scan: gzip files, compressed PNG text chunks and the compressed tables of web fonts (where image and font authors are written). */
function unpacked(raw: Buffer): Buffer[] {
  try {
    if (raw.length > 2 && raw[0] === 0x1f && raw[1] === 0x8b) return [gunzipSync(raw)];
    const magic = raw.toString("latin1", 0, 4);
    if (magic === "\u0089PNG") {
      const found: Buffer[] = [];
      for (let at = 8; at + 12 <= raw.length; at += 12 + raw.readUInt32BE(at)) {
        const type = raw.toString("latin1", at + 4, at + 8), data = raw.subarray(at + 8, at + 8 + raw.readUInt32BE(at));
        if (type === "zTXt" || type === "iCCP") found.push(inflateSync(data.subarray(data.indexOf(0) + 2)));
        if (type === "iTXt" && data[data.indexOf(0) + 1] === 1) { const language = data.indexOf(0, data.indexOf(0) + 3); found.push(inflateSync(data.subarray(data.indexOf(0, language + 1) + 1))); }
      }
      return found;
    }
    if (magic === "wOFF") {
      const found: Buffer[] = [];
      for (let table = 0, at = 44; table < raw.readUInt16BE(12); table++, at += 20) {
        const data = raw.subarray(raw.readUInt32BE(at + 4), raw.readUInt32BE(at + 4) + raw.readUInt32BE(at + 8));
        found.push(raw.readUInt32BE(at + 8) < raw.readUInt32BE(at + 12) ? inflateSync(data) : data);
      }
      return found;
    }
    if (magic === "wOF2") {
      let at = 48;
      const skip = (): void => { while (raw[at++]! & 0x80); };
      for (let table = 0; table < raw.readUInt16BE(12); table++) {
        const flags = raw[at++]!, tag = flags & 0x3f, transform = flags >> 6;
        if (tag === 0x3f) at += 4;
        skip();
        if (tag === 10 || tag === 11 ? transform === 0 : transform !== 0) skip();
      }
      return [brotliDecompressSync(raw.subarray(at, at + raw.readUInt32BE(20)))];
    }
  } catch {
    warnings.push(`a compressed container could not be opened (${raw.length} bytes)`);
  }
  return [];
}

/** 🧪️ Scans one content for private identity, local addresses, source maps and other hosts. */
function scan(label: string, content: string, markup: boolean): void {
  identity(label, content);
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
  if (name.length > 256) errors.push(`${name}: path longer than 256 characters`);
  const raw = readFileSync(path);
  scan(name, raw.toString("latin1"), MARKUP.has(extname(name)));
  for (const inner of unpacked(raw)) identity(name, inner.toString("latin1"));
  identity(`file name ${name}`, bytewise(name));
  if (/\.m?js$/u.test(name)) for (const match of readFileSync(path, "utf8").matchAll(/VITE_(S_DATA_DIR|SEMIO_STATIC_SITE):["'`]([^"'`]*)["'`]/gu)) built.add(`${match[1]}=${match[2]}`);
}
if (total >= 1_000_000_000) errors.push(`site is ${total} bytes, above 1 GB`);
else if (total >= 200_000_000) warnings.push(`site is ${total} bytes, above 200 MB`);

if (!built.has("S_DATA_DIR=/semio") || built.has("S_DATA_DIR=")) errors.push("built without the data folder /semio: a reload would lose every document");
if (!built.has("SEMIO_STATIC_SITE=1") || built.has("SEMIO_STATIC_SITE=")) errors.push("built without the static site switch");
for (const name of ["index.html", "404.html", ".nojekyll", "semio-site.json", "semio-routes.js", "semio-boot.js", "README.md", "NOTICE.txt", "LICENSE.md"]) if (!existsSync(join(root, name))) errors.push(`missing ${name}`);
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
  for (const match of readFileSync(path, "utf8").matchAll(/<(?:script|link|img)\b[^>]*?\b(?:src|href)="([^"]+)"/gu)) {
    const url = match[1]!;
    if (/^(data:|#)/u.test(url)) continue;
    if (/^[a-z]+:|^\/\//u.test(url)) errors.push(`${relative(root, path)}: loads from another origin: ${url}`);
    else if (!existsSync(local(url.replace(/^\.?\//u, "/")))) errors.push(`${relative(root, path)}: missing ${url}`);
  }
}
const [components] = values("--components"), [inventory] = values("--inventory");
errors.push(...siteEvidenceErrors(root, components ? resolve(components) : undefined), ...siteNoticeErrors(root, inventory ? JSON.parse(readFileSync(resolve(inventory), "utf8")) : undefined));
for (const route of routes) if (!LOCAL_ROUTES.test(route)) warnings.push(`server address without a server here: ${route}`);
console.log(JSON.stringify({ files: all.length, bytes: total, largest: all.toSorted((a, b) => b.bytes - a.bytes).slice(0, 5).map((row) => [relative(root, row.path), row.bytes]), otherHostsNamed: [...hosts].sort((a, b) => b[1] - a[1]).slice(0, 30), errors: [...new Set(errors)], warnings: [...new Set(warnings)].slice(0, 200) }, null, 2));
process.exit(errors.length ? 1 : 0);
