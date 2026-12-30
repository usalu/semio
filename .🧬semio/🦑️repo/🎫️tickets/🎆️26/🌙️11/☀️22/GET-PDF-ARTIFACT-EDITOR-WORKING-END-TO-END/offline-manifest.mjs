import { createHash } from "node:crypto";
import { constants } from "node:fs";
import { open, lstat, readdir, readFile, realpath } from "node:fs/promises";
import { dirname, extname, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

const roots = ["🧶️bundles", "🔌️plugin-modules", "renderer-modules", "🖼️assets"];
const extensions = new Set([".js", ".mjs", ".wasm", ".css", ".woff", ".woff2", ".ttf", ".otf", ".svg", ".bin", ".json", ".semio"]);
const excluded = new Set(["🧾️receipt.json", "🧾️sources.json", "🧾️transpile.json"]);
const reserved = new Set(["/semio-release-manifest.json", "/semio-release-worker.js"]);
const partsForbidden = /^(?:documents?|drafts?|archives?|uploads?|user-data)$/i;

/** 🧭️ Resolve one authored same-origin runtime reference without URL normalizing traversal. */
export function assetPath(value) {
  if (typeof value !== "string" || !value || /[%\\?#\u0000-\u001f\u007f]/u.test(value) || value.startsWith("//") || /^[a-z][a-z\d+.-]*:/i.test(value)) throw Error("invalid asset reference");
  const name = value.startsWith("./") ? value.slice(2) : value.startsWith("/") ? value.slice(1) : value;
  const parts = name.split("/");
  if (parts.some(x => !x || x === "." || x === ".." || partsForbidden.test(x))) throw Error("invalid asset path");
  const raw = "/" + parts.join("/");
  if (reserved.has(raw) || raw.startsWith("/_semio/")) throw Error("reserved asset path");
  return parts.join("/");
}
function urlFor(path) { return "/" + path.split("/").map(encodeURIComponent).join("/"); }
async function snapshot(path) {
  const before = await lstat(path);
  if (!before.isFile() || before.isSymbolicLink()) throw Error("not a regular file");
  const handle = await open(path, constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0));
  try {
    const opened = await handle.stat();
    if (!opened.isFile() || opened.dev !== before.dev || opened.ino !== before.ino) throw Error("asset changed before open");
    const hash = createHash("sha256"); let length = 0;
    for await (const chunk of handle.createReadStream({ autoClose: false })) { length += chunk.length; hash.update(chunk); }
    const after = await handle.stat();
    if (length !== opened.size || after.size !== opened.size || after.mtimeMs !== opened.mtimeMs) throw Error("asset changed while hashing");
    return { length, sha256: hash.digest("hex") };
  } finally { await handle.close(); }
}
/** 📦️ Build a deterministic manifest in memory; no output is written to the site. */
export async function makeManifest(site) {
  const root = resolve(site), stat = await lstat(root);
  if (!stat.isDirectory() || stat.isSymbolicLink() || await realpath(root) !== root) throw Error("site root must be a physical directory");
  const files = new Set();
  async function check(path) {
    const part = assetPath(path), components = part.split("/"); let current = root;
    for (const [index, component] of components.entries()) {
      current = join(current, component); const s = await lstat(current);
      if (s.isSymbolicLink() || (index < components.length - 1 && !s.isDirectory())) throw Error("symlink or invalid parent");
    }
    if (!((await lstat(current)).isFile())) throw Error("not a regular asset");
    files.add(part);
  }
  async function walk(path) {
    const current = join(root, path), st = await lstat(current);
    if (st.isSymbolicLink() || !st.isDirectory()) throw Error("unsafe runtime directory");
    for (const entry of await readdir(current, { withFileTypes: true })) {
      const name = `${path}/${entry.name}`; assetPath(name);
      if (entry.isSymbolicLink()) throw Error("symlink inside runtime directory");
      if (entry.isDirectory()) { if (entry.name !== "interfaces") await walk(name); }
      else if (entry.isFile() && !excluded.has(entry.name) && !entry.name.endsWith(".d.ts") && extensions.has(extname(entry.name))) await check(name);
      else if (!entry.isFile()) throw Error("unsupported filesystem entry");
    }
  }
  await check("index.html");
  const html = await readFile(join(root, "index.html"), "utf8");
  const refs = [...html.matchAll(/<(?:script|link)\b[^>]*\b(?:src|href)=["']([^"']+)["'][^>]*>/gi)].map(match => match[1]);
  if (!refs.length) throw Error("no authored boot assets");
  for (const ref of refs) await check(ref);
  for (const path of roots) await walk(path);
  const assets = [];
  for (const path of [...files].sort()) assets.push({ url: urlFor(path), ...await snapshot(join(root, path)) });
  const index = assets.find(x => x.url === "/index.html");
  assets.push({ ...index, url: "/" }); assets.sort((a,b) => a.url < b.url ? -1 : a.url > b.url ? 1 : 0);
  const generation = createHash("sha256").update(JSON.stringify({version:1,assets})).digest("hex");
  return { version: 1, generation, assets };
}
if (process.argv[1] && fileURLToPath(import.meta.url) === resolve(process.argv[1])) {
  if (process.argv.length !== 3) throw Error("usage: offline-manifest.mjs <site>");
  process.stdout.write(JSON.stringify(await makeManifest(process.argv[2])) + "\n");
}
