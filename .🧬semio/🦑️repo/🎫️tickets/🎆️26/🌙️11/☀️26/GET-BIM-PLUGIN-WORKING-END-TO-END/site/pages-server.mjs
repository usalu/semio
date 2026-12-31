/** 🐙️ A local host that answers like GitHub Pages: ten minutes of freshness, validators, gzip for the types the host compresses, one shared pipe of a given width.
 * usage: bun pages-server.mjs <folder or link to it> <port> <request log> [Mbit/s] [latency ms] [max-age s] */
import { appendFileSync, createReadStream, lstatSync, readFileSync, realpathSync, rmSync, statSync } from "node:fs";
import { extname, isAbsolute, join, relative, sep } from "node:path";
import { createGzip, gzipSync } from "node:zlib";
import { createServer } from "node:http";
import { Readable } from "node:stream";
import { pipeline } from "node:stream/promises";
import { parseRange } from "./range.mjs";
import { committedCohortHeadV1, oldRootPinsV1, readCommittedRootV1 } from "./upgrade-custody.mjs";
import { createHash } from "node:crypto";
import { readdir, lstat, realpath } from "node:fs/promises";

const [root, port, log, mbit = "0", latency = "0", age = "600", oldRoot, candidateRoot, baselinePath, baselinePin, cohort = "committed", candidatePin] = process.argv.slice(2);
const types = { ".html": "text/html; charset=utf-8", ".js": "application/javascript; charset=utf-8", ".mjs": "application/javascript; charset=utf-8", ".css": "text/css; charset=utf-8", ".json": "application/json; charset=utf-8", ".svg": "image/svg+xml", ".wasm": "application/wasm", ".ttf": "font/ttf", ".otf": "font/otf", ".woff": "font/woff", ".woff2": "font/woff2", ".png": "image/png", ".jpg": "image/jpeg", ".ico": "image/vnd.microsoft.icon", ".glb": "model/gltf-binary" };
const compressed = new Set([".html", ".js", ".mjs", ".css", ".json", ".svg", ".wasm", ".ttf", ".otf", ".ico", ".glb", ".bin", ".semio", ".txt", ".md", ".3dm", ".hdr", ""]);
const acceptsGzip = (header = "") => { const weights = new Map(); for (const item of header.toLowerCase().split(",")) { const [encoding, ...parameters] = item.split(";").map(value => value.trim()); const parameter = parameters.find(value => /^q\s*=/u.test(value)); const weight = parameter?.slice(parameter.indexOf("=") + 1).trim() ?? "1"; weights.set(encoding, /^(?:0(?:\.\d{0,3})?|1(?:\.0{0,3})?)$/u.test(weight) ? Number(weight) : 0); } return (weights.get("gzip") ?? weights.get("*") ?? 0) > 0; };
const rate = Number(mbit) * 125, cache = new Map();
let free = 0;

const hashFile = async path => { const hash = createHash("sha256"); let bytes = 0; for await (const chunk of createReadStream(path)) { hash.update(chunk); bytes += chunk.length; } return { bytes, sha256: hash.digest("hex") }; };
const verifyFile = async (path, expected, checkMode = true) => { const info = lstatSync(path); if (!info.isFile() || info.isSymbolicLink() || checkMode && Boolean(info.mode & 0o111) !== expected.executable) throw new Error("Invalid retained file " + expected.path); const actual = await hashFile(path); if (actual.bytes !== expected.bytes || actual.sha256 !== expected.sha256) throw new Error("Retained file changed " + expected.path); };
const filesBelow = async (base, prefix) => {
  const result = [];
  async function walk(path) {
    for (const entry of await readdir(join(base, path), { withFileTypes: true })) {
      const name = path + "/" + entry.name;
      if (entry.isDirectory()) await walk(name);
      else if (entry.isFile()) result.push(name);
      else throw new Error("Unexpected retained entry " + name);
    }
  }
  await walk(prefix); return result;
};
async function prepareUnion() {
  if (![oldRoot, candidateRoot, baselinePath, baselinePin].some(Boolean)) return null;
  if (![oldRoot, candidateRoot, baselinePath, baselinePin].every(Boolean) || !/^[a-f0-9]{64}$/u.test(baselinePin)) throw new Error("Expected old root, candidate root, baseline and its SHA-256");
  const bytes = readFileSync(baselinePath);
  if (createHash("sha256").update(bytes).digest("hex") !== baselinePin) throw new Error("Union baseline digest changed");
  const baseline = JSON.parse(bytes.toString("utf8"));
  if (!["committed", "current"].includes(cohort)) throw new Error("Invalid union cohort");
  const names = cohort === "committed" ? baseline.committedTrees : baseline.currentTrees;
  if (baseline.schema !== "bim-pages-checkout/v1" || !Array.isArray(names) || !names.length || !Array.isArray(baseline.files)) throw new Error("Invalid union baseline");
  const old = await realpath(oldRoot), candidate = await realpath(candidateRoot);
  const distinct = (root, other) => { const path = relative(root, other); return path === ".." || path.startsWith(".." + sep) || isAbsolute(path); };
  if (!distinct(old, candidate) || !distinct(candidate, old)) throw new Error("Union roots must be disjoint");
  const compact = candidatePin ? (await (await import("../pages-install.ts")).readSealedBimPagesCandidateV1(candidate, candidatePin)).view : null;
  const compactEntries = new Map((compact?.entries ?? []).map(entry => [entry.path, entry]));
  const canonical = new Set();
  for (const tree of names) { if (typeof tree !== "string" || !tree || tree === "." || tree === ".." || /[\\/:\u0000-\u001f]/u.test(tree) || canonical.has(tree.normalize("NFC").toLowerCase())) throw new Error("Invalid selected tree"); canonical.add(tree.normalize("NFC").toLowerCase()); }
  for (const name of await readdir(candidate)) { const tree = names.find(item => item.normalize("NFC").toLowerCase() === name.normalize("NFC").toLowerCase()); if (tree && tree !== name) throw new Error("Candidate aliases retained tree " + name); }
  const receipt = lstatSync(join(old, "release.json")); if (!receipt.isFile() || receipt.isSymbolicLink()) throw new Error("Invalid old release receipt");
  if (cohort === "current") {
    for (const path of ["index.html", "release.json", "storage-worker.js"]) {
      const rows = baseline.files.filter(entry => entry?.path === path);
      if (rows.length !== 1 || !Number.isSafeInteger(rows[0].bytes) || !/^[a-f0-9]{64}$/u.test(rows[0].sha256) || typeof rows[0].executable !== "boolean") throw new Error("Missing reviewed current entry " + path);
      await verifyFile(join(old, path), rows[0]);
    }
  }
  const rootPins = process.env.SEMIO_UPGRADE_STRICT === "1" ? await oldRootPinsV1(baseline, cohort) : null;
  if (rootPins) for (const entry of rootPins.values()) await verifyFile(join(old, entry.path), entry, cohort === "current");
  const release = JSON.parse(readFileSync(join(old, "release.json"), "utf8"));
  if (!Array.isArray(release.trees) || release.trees.length !== names.length || names.some(tree => !release.trees.includes("/" + tree + "/"))) throw new Error("Old release trees differ from baseline");
  const files = new Map(), aliases = new Set();
  for (const entry of baseline.files) {
    if (!entry || typeof entry.path !== "string" || !names.some(tree => entry.path.startsWith(tree + "/"))) continue;
    const path = entry.path, alias = path.normalize("NFC").toLowerCase();
    if (/[\\:\u0000-\u001f]/u.test(path) || path.split("/").some(part => !part || part === "." || part === "..") || aliases.has(alias) || !Number.isSafeInteger(entry.bytes) || entry.bytes < 0 || !/^[a-f0-9]{64}$/u.test(entry.sha256) || typeof entry.executable !== "boolean") throw new Error("Invalid retained inventory row");
    aliases.add(alias); files.set(path, entry);
  }
  let done = 0;
  for (const tree of names) {
    const oldTree = await lstat(join(old, tree)); if (!oldTree.isDirectory() || oldTree.isSymbolicLink()) throw new Error("Invalid old retained tree " + tree);
    const actual = await filesBelow(old, tree);
    if (!actual.length) throw new Error("Empty retained tree " + tree);
    for (const path of actual) { const entry = files.get(path); if (!entry) throw new Error("Unexpected old asset " + path); await verifyFile(join(old, path), entry); if (++done % 100 === 0) console.log(`[union] verified ${done} old assets`); }
    for (const path of files.keys()) if (path.startsWith(tree + "/") && !actual.includes(path)) throw new Error("Missing old asset " + path);
    if (!compact && await lstat(join(candidate, tree)).catch(error => { if (error.code === "ENOENT") return undefined; throw error; })) {
      const retained = await lstat(join(candidate, tree)); if (!retained.isDirectory() || retained.isSymbolicLink()) throw new Error("Invalid candidate retained tree " + tree);
      for (const path of await filesBelow(candidate, tree)) { const entry = files.get(path); if (!entry) throw new Error("Candidate adds a retained asset " + path); await verifyFile(join(candidate, path), entry, false); }
    }
  }
  if (compact) for (const [path, entry] of compactEntries) {
    const tree = names.find(name => path.normalize("NFC").toLowerCase().startsWith(name.normalize("NFC").toLowerCase() + "/"));
    if (tree) { const prior = files.get(path); if (!prior || prior.bytes !== entry.bytes || prior.sha256 !== entry.sha256) throw new Error("Candidate collides with retained file " + path); }
  }
  console.log(`[union] ${cohort}: verified ${done} old assets; candidate collisions checked`);
  return { old, candidate, files, trees: names, compact, compactEntries, rootPins, cohort, baseline };
}
const union = await prepareUnion();

/** 🚰️ Every response shares one pipe: a chunk leaves when the chunks before it have left. */
const paced = (body, torn) => new ReadableStream({ start() { this.at = 0; }, async pull(controller) {
  if (torn && this.at >= body.length / 2) return controller.error(new Error("torn"));
  const chunk = body.subarray(this.at, this.at + 16384);
  free = Math.max(free, performance.now()) + (rate ? chunk.length / rate : 0);
  await Bun.sleep(Math.max(0, free - performance.now()));
  controller.enqueue(chunk);
  if ((this.at += chunk.length) >= body.length) controller.close();
} });

async function serve(request) {
  let path = "", name, file, opened, oldRootBytes;
  const note = (status, bytes, encoding) => appendFileSync(log, `${JSON.stringify({ at: Date.now(), method: request.method, path, status, bytes, encoding, raw: file?.size ?? 0 })}\n`);
  try {
    const raw = request.url.split(/[?#]/u, 1)[0];
    path = decodeURIComponent(raw);
    const parts = path.slice(1).split("/");
    if (!path.startsWith("/") || /[\\\u0000-\u001f]/u.test(path) || parts.some((part, index) => part === "." || part === ".." || part.toLowerCase() === ".git" || !part && index !== parts.length - 1)) throw new Error("Invalid path");
    if (!parts.at(-1)) parts[parts.length - 1] = "index.html";
    const physicalRoot = realpathSync(root), requested = parts.join("/"), entry = union?.files.get(requested), inRetainedTree = union?.trees.some(tree => requested.startsWith(tree + "/"));
    if (union?.rootPins && physicalRoot === union.old && !inRetainedTree) {
      if (requested.includes("/")) throw Error("Unapproved old path");
      let expected = union.rootPins.get(requested);
      if (!expected && union.cohort === "committed") {
        const bytes = await readCommittedRootV1(union.baseline.root, committedCohortHeadV1(union.baseline), requested);
        expected = { path: requested, bytes: bytes.length, sha256: createHash("sha256").update(bytes).digest("hex") };
      } else if (!expected) {
        const rows = union.baseline.files.filter(entry => entry.path === requested);
        if (rows.length !== 1) throw Error("Unapproved old root");
        expected = rows[0];
      }
      await verifyFile(join(union.old, requested), expected, union.cohort === "current");
      oldRootBytes = readFileSync(join(union.old, requested));
      if (oldRootBytes.length !== expected.bytes || createHash("sha256").update(oldRootBytes).digest("hex") !== expected.sha256) throw Error("Old root changed");
    }
    const locate = base => { let current = base; for (const part of parts) { current = join(current, part); if (lstatSync(current).isSymbolicLink()) throw new Error("Symbolic link"); } const resolved = realpathSync(current), rel = relative(base, resolved); if (!rel || rel === ".." || rel.startsWith(".." + sep) || isAbsolute(rel)) throw new Error("Outside root"); return resolved; };
    if (union?.rootPins && physicalRoot === union.old && inRetainedTree) {
      if (!entry) throw Error("Unapproved old asset");
      await verifyFile(join(union.old, requested), entry);
      oldRootBytes = readFileSync(join(union.old, requested));
      if (oldRootBytes.length !== entry.bytes || createHash("sha256").update(oldRootBytes).digest("hex") !== entry.sha256) throw Error("Old asset changed");
    }
    if (union && physicalRoot === union.candidate && inRetainedTree && !entry) throw new Error("Unapproved retained path");
    if (union?.compact && physicalRoot === union.candidate && union.compactEntries.has(requested)) {
      opened = await union.compact.openFile(requested); name = requested; file = { size: opened.bytes, mtimeMs: 0, isFile: () => true };
    } else {
      if (union?.compact && physicalRoot === union.candidate && !entry) throw Error("Undeclared candidate path");
      try { name = locate(physicalRoot); }
      catch (error) { if (!union || physicalRoot !== union.candidate || !entry || error.code !== "ENOENT") throw error; name = locate(union.old); }
      if (union && physicalRoot === union.candidate && entry) await verifyFile(name, entry, name.startsWith(union.old + sep));
      file = statSync(name);
    }
  } catch { await opened?.handle.close(); note(404, 0); return new Response("not found", { status: 404 }); }
  if (Number(latency)) await Bun.sleep(Number(latency));
  if (!file?.isFile()) { note(404, 0); return new Response("not found", { status: 404, headers: { "content-type": "text/html; charset=utf-8" } }); }
  const extension = extname(name), etag = opened ? `"${opened.sha256}"` : `W/"${Math.trunc(file.mtimeMs / 1000).toString(16)}-${file.size.toString(16)}"`;
  const headers = { "content-type": types[extension] ?? (opened && extension === ".txt" ? "text/plain; charset=utf-8" : opened && extension === ".md" ? "text/markdown; charset=utf-8" : "application/octet-stream"), "cache-control": `max-age=${age}`, etag, "last-modified": new Date(file.mtimeMs).toUTCString() };
  if (request.headers.get("if-none-match") === etag) { await opened?.handle.close(); note(304, 0); return new Response(null, { status: 304, headers }); }
  const range = request.method === "GET" && !request.headers.has("if-range") && request.headers.get("range");
  const part = range && parseRange(range, file.size);
  if (part) {
    headers["accept-ranges"] = "bytes";
    if (part.unsatisfiable) { await opened?.handle.close(); headers["content-range"] = `bytes */${file.size}`; headers["content-length"] = "0"; note(416, 0); return new Response(null, { status: 416, headers }); }
    headers["content-range"] = `bytes ${part.start}-${part.end}/${file.size}`; headers["content-length"] = String(part.end - part.start + 1);
    let body = oldRootBytes ? Readable.toWeb(Readable.from([oldRootBytes.subarray(part.start, part.end + 1)])) : Readable.toWeb(opened ? opened.handle.createReadStream({ start: part.start, end: part.end, autoClose: true }) : createReadStream(name, { start: part.start, end: part.end }));
    if (rate) body = body.pipeThrough(new TransformStream({ async transform(chunk, controller) { free = Math.max(free, performance.now()) + chunk.length / rate; await Bun.sleep(Math.max(0, free - performance.now())); controller.enqueue(chunk); } }));
    note(206, part.end - part.start + 1); return new Response(body, { status: 206, headers });
  }
  const gzip = (!opened || file.size > 0) && compressed.has(extension) && (opened ? acceptsGzip(request.headers.get("accept-encoding") ?? "") : /\bgzip\b/u.test(request.headers.get("accept-encoding") ?? ""));
  if (opened) {
    if (gzip) headers["content-encoding"] = "gzip";
    else headers["content-length"] = String(file.size);
    if (request.method === "HEAD" || file.size === 0) { await opened.handle.close(); note(200, 0, gzip ? "gzip" : undefined); return new Response(null, { headers }); }
    let source = opened.handle.createReadStream({ autoClose: true });
    if (gzip) { const input = source; source = input.pipe(createGzip({ level: 6 })); source.once("close", () => input.destroy()); input.once("error", error => source.destroy(error)); }
    let body = Readable.toWeb(source);
    if (rate) body = body.pipeThrough(new TransformStream({ async transform(chunk, controller) { free = Math.max(free, performance.now()) + chunk.length / rate; await Bun.sleep(Math.max(0, free - performance.now())); controller.enqueue(chunk); } }));
    note(200, file.size, gzip ? "gzip" : undefined); return new Response(body, { headers });
  }
  const key = `${name} ${etag} ${gzip}`;
  if (oldRootBytes) cache.set(key, gzip ? gzipSync(oldRootBytes, { level: 6 }) : oldRootBytes);
  else if (!cache.has(key)) cache.set(key, gzip ? gzipSync(readFileSync(name), { level: 6 }) : readFileSync(name));
  const body = cache.get(key);
  if (gzip) headers["content-encoding"] = "gzip";
  headers["content-length"] = String(body.length);
  note(200, body.length, gzip ? "gzip" : undefined);
  /* A file `<log>.break` names part of a path whose next answer breaks off halfway. */
  let torn = false;
  try { torn = path.includes(readFileSync(`${log}.break`, "utf8").trim()); } catch {}
  if (torn) { rmSync(`${log}.break`); delete headers["content-length"]; }
  return new Response(request.method === "HEAD" ? null : torn || (rate && body.length) ? paced(body, torn) : body, { headers });
}
const server = createServer(async (request, response) => {
  try {
    const result = await serve({ url: request.url ?? "", method: request.method, headers: new Headers(request.headers) });
    response.writeHead(result.status, Object.fromEntries(result.headers));
    if (result.body) await pipeline(Readable.fromWeb(result.body), response);
    else response.end();
  } catch { if (response.headersSent) response.destroy(); else response.writeHead(500).end(); }
});
server.listen(Number(port), "127.0.0.1", () => {
  const address = server.address();
  if (!address || typeof address === "string") throw new Error("Missing bound Pages address");
  if (process.send) process.send({ schema: "semio.pages-host-ready/v1", pid: process.pid, root, host: "127.0.0.1", port: address.port });
  console.log(`pages ${root} on ${address.port} at ${mbit || "unlimited"} Mbit/s`);
});
if (process.send) process.once("disconnect", () => server.close());
