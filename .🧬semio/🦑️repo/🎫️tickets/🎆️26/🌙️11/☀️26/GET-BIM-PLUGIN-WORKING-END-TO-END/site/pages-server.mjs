/** 🐙️ A local host that answers like GitHub Pages: ten minutes of freshness, validators, gzip for the types the host compresses, one shared pipe of a given width.
 * usage: bun pages-server.mjs <folder or link to it> <port> <request log> [Mbit/s] [latency ms] [max-age s] */
import { appendFileSync, readFileSync, rmSync, statSync } from "node:fs";
import { extname, join, normalize } from "node:path";
import { gzipSync } from "node:zlib";

const [root, port, log, mbit = "0", latency = "0", age = "600"] = process.argv.slice(2);
const types = { ".html": "text/html; charset=utf-8", ".js": "application/javascript; charset=utf-8", ".mjs": "application/javascript; charset=utf-8", ".css": "text/css; charset=utf-8", ".json": "application/json; charset=utf-8", ".svg": "image/svg+xml", ".wasm": "application/wasm", ".ttf": "font/ttf", ".otf": "font/otf", ".woff": "font/woff", ".woff2": "font/woff2", ".png": "image/png", ".jpg": "image/jpeg", ".ico": "image/vnd.microsoft.icon", ".glb": "model/gltf-binary" };
const compressed = new Set([".html", ".js", ".mjs", ".css", ".json", ".svg", ".wasm", ".ttf", ".otf", ".ico", ".glb", ".bin", ".semio", ".txt", ".md", ".3dm", ".hdr", ""]);
const rate = Number(mbit) * 125, cache = new Map();
let free = 0;

/** 🚰️ Every response shares one pipe: a chunk leaves when the chunks before it have left. */
const paced = (body, torn) => new ReadableStream({ start() { this.at = 0; }, async pull(controller) {
  if (torn && this.at >= body.length / 2) return controller.error(new Error("torn"));
  const chunk = body.subarray(this.at, this.at + 16384);
  free = Math.max(free, performance.now()) + (rate ? chunk.length / rate : 0);
  await Bun.sleep(Math.max(0, free - performance.now()));
  controller.enqueue(chunk);
  if ((this.at += chunk.length) >= body.length) controller.close();
} });

Bun.serve({ port: Number(port), hostname: "127.0.0.1", idleTimeout: 0, async fetch(request) {
  const path = decodeURIComponent(new URL(request.url).pathname), name = join(root, normalize(path.endsWith("/") ? `${path}index.html` : path));
  if (Number(latency)) await Bun.sleep(Number(latency));
  let file;
  try { file = statSync(name); } catch {}
  const note = (status, bytes, encoding) => appendFileSync(log, `${JSON.stringify({ at: Date.now(), method: request.method, path, status, bytes, encoding, raw: file?.size ?? 0 })}\n`);
  if (!file?.isFile()) { note(404, 0); return new Response("not found", { status: 404, headers: { "content-type": "text/html; charset=utf-8" } }); }
  const extension = extname(name), etag = `W/"${Math.trunc(file.mtimeMs / 1000).toString(16)}-${file.size.toString(16)}"`;
  const headers = { "content-type": types[extension] ?? "application/octet-stream", "cache-control": `max-age=${age}`, etag, "last-modified": new Date(file.mtimeMs).toUTCString() };
  if (request.headers.get("if-none-match") === etag) { note(304, 0); return new Response(null, { status: 304, headers }); }
  const gzip = compressed.has(extension) && /\bgzip\b/u.test(request.headers.get("accept-encoding") ?? "");
  const key = `${name} ${etag} ${gzip}`;
  if (!cache.has(key)) cache.set(key, gzip ? gzipSync(readFileSync(name), { level: 6 }) : readFileSync(name));
  const body = cache.get(key);
  if (gzip) headers["content-encoding"] = "gzip";
  headers["content-length"] = String(body.length);
  note(200, body.length, gzip ? "gzip" : undefined);
  /* A file `<log>.break` names part of a path whose next answer breaks off halfway. */
  let torn = false;
  try { torn = path.includes(readFileSync(`${log}.break`, "utf8").trim()); } catch {}
  if (torn) { rmSync(`${log}.break`); delete headers["content-length"]; }
  return new Response(request.method === "HEAD" ? null : torn || (rate && body.length) ? paced(body, torn) : body, { headers });
} });
console.log(`pages ${root} on ${port} at ${mbit || "unlimited"} Mbit/s`);
