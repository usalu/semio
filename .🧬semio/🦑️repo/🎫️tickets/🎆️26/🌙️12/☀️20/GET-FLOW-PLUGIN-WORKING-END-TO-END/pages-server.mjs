// 🌐️ Serves a folder the way GitHub Pages does: no cross-origin headers, 404.html for unknown paths, gzip for text and wasm, ten minutes of cache: node pages-server.mjs <folder> <port>
import { createServer } from "node:http";
import { createReadStream, existsSync, statSync } from "node:fs";
import { extname, join, normalize } from "node:path";
import { createGzip } from "node:zlib";
const [root, port] = [process.argv[2], Number(process.argv[3])];
const types = { ".html": "text/html; charset=utf-8", ".js": "application/javascript; charset=utf-8", ".mjs": "application/javascript; charset=utf-8", ".css": "text/css; charset=utf-8", ".json": "application/json; charset=utf-8", ".wasm": "application/wasm", ".svg": "image/svg+xml", ".png": "image/png", ".ico": "image/x-icon", ".woff2": "font/woff2", ".txt": "text/plain; charset=utf-8", ".webmanifest": "application/manifest+json" };
const packed = new Set([".html", ".js", ".mjs", ".css", ".json", ".wasm", ".svg", ".txt", ".webmanifest"]);
createServer((request, response) => {
  const path = normalize(decodeURIComponent(new URL(request.url, "http://x").pathname));
  let file = join(root, path), status = 200;
  if (!file.startsWith(root)) { response.writeHead(400).end(); return; }
  if (existsSync(file) && statSync(file).isDirectory()) {
    if (!path.endsWith("/")) { response.writeHead(301, { location: `${path}/` }).end(); return; }
    file = join(file, "index.html");
  }
  if (!existsSync(file) && existsSync(`${file}.html`)) file += ".html";
  if (!existsSync(file)) { status = 404; file = join(root, "404.html"); console.log("404", path); }
  if (!existsSync(file)) { response.writeHead(404).end("404"); return; }
  const kind = extname(file), zip = packed.has(kind) && /gzip/.test(request.headers["accept-encoding"] ?? "");
  response.writeHead(status, { "content-type": types[kind] ?? "application/octet-stream", "cache-control": "max-age=600", "access-control-allow-origin": "*", ...(zip ? { "content-encoding": "gzip" } : { "content-length": statSync(file).size }) });
  const stream = createReadStream(file);
  zip ? stream.pipe(createGzip()).pipe(response) : stream.pipe(response);
}).listen(port, "127.0.0.1", () => console.log(`http://localhost:${port}`));
