/** 🌐️ Serves a built folder like GitHub Pages: static files only, no extra headers, exact letter case, `404.html` for what is missing. `--encode` declares `content-encoding: gzip` on gzip payloads, as some static hosts do; `/__measure` is the local timing page; `SERVE_RATE` (bit/s) paces all answers together like a slow line, `SERVE_GZIP` compresses text and wasm in transit, `SERVE_LOG` names a file that lists each request, `SERVE_PORT` fixes the port. */
import { appendFileSync, createReadStream, readdirSync, statSync, writeFileSync, readFileSync } from "node:fs";
import { createServer } from "node:http";
import { extname, join, resolve } from "node:path";
import { PassThrough, pipeline, Readable, Transform } from "node:stream";
import { gzipSync } from "node:zlib";

const [folder, portFile, mode] = process.argv.slice(2);
if (!folder || !portFile) throw Error("usage: serve.mjs <folder> <port-file> [--encode]");
const root = resolve(folder), rate = Number(process.env.SERVE_RATE ?? 0);
let free = 0;
const pace = () => rate ? new Transform({ highWaterMark: 65536, transform(chunk, _encoding, done) { free = Math.max(free, performance.now()) + chunk.length * 8 / rate * 1000; setTimeout(done, free - performance.now(), null, chunk); } }) : new PassThrough();
const types = { ".html": "text/html; charset=utf-8", ".js": "text/javascript; charset=utf-8", ".mjs": "text/javascript; charset=utf-8", ".css": "text/css; charset=utf-8", ".json": "application/json", ".wasm": "application/wasm", ".svg": "image/svg+xml", ".png": "image/png", ".ico": "image/x-icon", ".woff": "font/woff", ".woff2": "font/woff2", ".ttf": "font/ttf", ".md": "text/markdown; charset=utf-8", ".txt": "text/plain; charset=utf-8", ".bin": "application/octet-stream" };

const exact = segments => {
  let path = root;
  for (const segment of segments) {
    if (segment === ".." || segment === ".git" || !statSync(path).isDirectory() || !readdirSync(path).includes(segment)) return undefined;
    path = join(path, segment);
  }
  if (statSync(path).isDirectory()) return exact([...segments, "index.html"]);
  return path;
};

const compressible = new Set([".html", ".js", ".mjs", ".css", ".json", ".wasm", ".svg"]), packed = new Map();
const chunks = function* (bytes) { for (let at = 0; at < bytes.length; at += 65536) yield bytes.subarray(at, at + 65536); };
const server = createServer((request, response) => {
  if (request.url === "/__measure") return void response.writeHead(200, { "content-type": "text/html; charset=utf-8" }).end(readFileSync(new URL("./measure.html", import.meta.url)));
  let path;
  try { path = exact(decodeURIComponent(new URL(request.url, "http://local").pathname).split("/").filter(Boolean)); } catch { path = undefined; }
  const found = path !== undefined;
  if (process.env.SERVE_LOG) appendFileSync(process.env.SERVE_LOG, `${found ? 200 : 404}\t${found ? statSync(path).size : 0}\t${decodeURIComponent(request.url.split("?")[0])}\n`);
  if (!found) path = exact(["404.html"]);
  if (path === undefined) return void response.writeHead(404).end();
  if (process.env.SERVE_GZIP && compressible.has(extname(path)) && /\bgzip\b/.test(request.headers["accept-encoding"] ?? "")) {
    const key = `${path}:${statSync(path).mtimeMs}`, bytes = packed.get(key) ?? packed.set(key, gzipSync(readFileSync(path), { level: 6 })).get(key);
    response.writeHead(found ? 200 : 404, { "content-type": types[extname(path)], "content-length": bytes.length, "content-encoding": "gzip", "cache-control": "max-age=600" });
    return void (request.method === "HEAD" ? response.end() : pipeline(Readable.from(chunks(bytes)), pace(), response, () => {}));
  }
  response.writeHead(found ? 200 : 404, { "content-type": types[extname(path)] ?? "application/octet-stream", "content-length": statSync(path).size, "cache-control": "max-age=600", ...(mode === "--encode" && path.endsWith(".gz.bin") ? { "content-encoding": "gzip" } : {}) });
  if (request.method === "HEAD") return void response.end();
  pipeline(createReadStream(path), pace(), response, () => {});
});
server.listen(Number(process.env.SERVE_PORT ?? 0), "127.0.0.1", () => writeFileSync(portFile, `${server.address().port} ${process.pid}\n`));
for (const signal of ["SIGINT", "SIGTERM"]) process.once(signal, () => { server.closeAllConnections(); server.close(() => process.exit()); });
