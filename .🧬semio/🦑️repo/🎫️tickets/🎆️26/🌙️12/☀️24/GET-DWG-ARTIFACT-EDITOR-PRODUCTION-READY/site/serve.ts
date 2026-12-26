/** 🌐️ A local stand-in for GitHub Pages: `repo <this file> <folder> [port]`. Same kinds of MIME types, gzip for compressible types, `404.html` with status 404, case-sensitive paths, no isolation headers. */
import { createHash } from "node:crypto";
import { createServer } from "node:http";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { extname, join, resolve } from "node:path";
import { gzipSync } from "node:zlib";

const TYPES: Record<string, string> = { ".html": "text/html; charset=utf-8", ".js": "application/javascript; charset=utf-8", ".mjs": "application/javascript; charset=utf-8", ".css": "text/css; charset=utf-8", ".json": "application/json; charset=utf-8", ".wasm": "application/wasm", ".svg": "image/svg+xml", ".png": "image/png", ".jpg": "image/jpeg", ".ico": "image/x-icon", ".woff": "font/woff", ".woff2": "font/woff2", ".ttf": "font/ttf", ".txt": "text/plain; charset=utf-8", ".md": "text/markdown; charset=utf-8" };
const COMPRESSED = /^(text\/|application\/(javascript|json|wasm)|image\/svg)/u;
const root = resolve(process.argv[2] ?? "."), port = Number(process.argv[3] ?? 8799);

/** 🔎️ Finds a file only under its exact spelled name, because the host's file system is case sensitive. */
function exact(segments: string[]): string | null {
  let current = root;
  for (const segment of segments) {
    if (segment === "" || segment === "." || segment === ".." || segment === ".git") return null;
    let names: string[];
    try { names = readdirSync(current); } catch { return null; }
    const name = names.find((entry) => entry === segment);
    if (name === undefined) return null;
    current = join(current, name);
  }
  return current;
}

createServer((request, response) => {
  if (request.method !== "GET" && request.method !== "HEAD") { response.writeHead(405); return response.end(); }
  const url = new URL(request.url ?? "/", "http://localhost");
  let segments: string[];
  try { segments = url.pathname.split("/").slice(1).map(decodeURIComponent); } catch { response.writeHead(400); return response.end(); }
  const directory = segments.at(-1) === "";
  if (directory) segments.pop();
  let path = exact(segments), status = 200;
  if (path !== null && statSync(path).isDirectory()) {
    if (!directory && url.pathname !== "/") { response.writeHead(301, { location: `${url.pathname}/${url.search}` }); return response.end(); }
    path = exact([...segments, "index.html"]);
  }
  if (path === null || !statSync(path).isFile()) { status = 404; path = exact(["404.html"]); }
  if (path === null) { response.writeHead(404); return response.end("404"); }
  const type = TYPES[extname(path).toLowerCase()] ?? "application/octet-stream";
  let body: Buffer = readFileSync(path);
  const headers: Record<string, string | number> = { "content-type": type, "cache-control": "max-age=600", etag: `"${createHash("sha1").update(body).digest("hex")}"` };
  if (COMPRESSED.test(type) && /\bgzip\b/u.test(String(request.headers["accept-encoding"] ?? ""))) { body = gzipSync(body); headers["content-encoding"] = "gzip"; headers["vary"] = "Accept-Encoding"; }
  headers["content-length"] = body.length;
  response.writeHead(status, headers);
  response.end(request.method === "HEAD" ? undefined : body);
  console.log(status, request.method, url.pathname);
}).listen(port, "127.0.0.1", () => console.log(`serving ${root} on http://127.0.0.1:${port}/`));
