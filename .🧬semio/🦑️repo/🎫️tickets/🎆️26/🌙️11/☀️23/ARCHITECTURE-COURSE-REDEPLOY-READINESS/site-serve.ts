/** 🧊️ Serves a staged CDN directory of the course site like a static CDN: files as they are, Brotli or gzip for text, immutable caching for `/assets/*`, `index.html` for a directory, `404.html` with status 404 for anything else.
 * Usage (from the repository root): node <this file> [directory (default: the staged `dist/pages/course`)] [port (default: 6062)] */
import { existsSync, readFileSync, statSync } from "node:fs";
import { createServer } from "node:http";
import { extname, join, resolve, sep } from "node:path";
import { brotliCompressSync, gzipSync } from "node:zlib";

const pages = resolve(process.argv[2] ?? join(import.meta.dirname, "../../../../../../../🎓️teaching/🏛️architecture/📚️course/📦️packages/🟦️typescript/dist/pages/course"));
const port = Number(process.argv[3] ?? 6062);
const types: Readonly<Record<string, string>> = { ".html": "text/html; charset=utf-8", ".js": "text/javascript", ".css": "text/css", ".json": "application/json", ".webmanifest": "application/manifest+json", ".svg": "image/svg+xml", ".png": "image/png", ".ico": "image/x-icon", ".pdf": "application/pdf", ".txt": "text/plain; charset=utf-8", ".wasm": "application/wasm", ".woff2": "font/woff2" };
const compressible = new Set([".html", ".js", ".css", ".json", ".webmanifest", ".svg", ".txt", ".ico", ".wasm"]);
const encoded = new Map<string, Buffer>();
createServer((request, response) => {
  const path = decodeURIComponent(new URL(request.url ?? "/", "http://localhost").pathname);
  let file = resolve(pages, "." + path);
  if (!file.startsWith(pages + sep) && file !== pages) file = join(pages, "404.html");
  if (existsSync(file) && statSync(file).isDirectory()) file = join(file, "index.html");
  const found = existsSync(file);
  if (!found) file = join(pages, "404.html");
  const extension = extname(file);
  const accepted = String(request.headers["accept-encoding"] ?? "");
  const encoding = compressible.has(extension) ? (/\bbr\b/u.test(accepted) ? "br" : /\bgzip\b/u.test(accepted) ? "gzip" : "") : "";
  let body = readFileSync(file);
  if (encoding) {
    const key = encoding + file;
    if (!encoded.has(key)) encoded.set(key, encoding === "br" ? brotliCompressSync(body) : gzipSync(body, { level: 9 }));
    body = encoded.get(key)!;
    response.setHeader("content-encoding", encoding);
  }
  response.statusCode = found ? 200 : 404;
  response.setHeader("vary", "accept-encoding");
  response.setHeader("content-type", types[extension] ?? "application/octet-stream");
  response.setHeader("cache-control", found && path.startsWith("/assets/") ? "public, max-age=31536000, immutable" : "public, max-age=0, must-revalidate");
  response.setHeader("content-length", body.length);
  response.end(body);
}).listen(port, "127.0.0.1", () => console.log(`[site-serve] ${pages} answers on http://127.0.0.1:${port}`));
