/** 🌐️ Serves a built folder like GitHub Pages: static files only, no extra headers, exact letter case, `404.html` for what is missing. `--encode` declares `content-encoding: gzip` on gzip payloads, as some static hosts do; `/__measure` is the local timing page. */
import { createReadStream, readdirSync, statSync, writeFileSync, readFileSync } from "node:fs";
import { createServer } from "node:http";
import { extname, join, resolve } from "node:path";

const [folder, portFile, mode] = process.argv.slice(2);
if (!folder || !portFile) throw Error("usage: serve.mjs <folder> <port-file> [--encode]");
const root = resolve(folder);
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

const server = createServer((request, response) => {
  if (request.url === "/__measure") return void response.writeHead(200, { "content-type": "text/html; charset=utf-8" }).end(readFileSync("/dev/null"));
  let path;
  try { path = exact(decodeURIComponent(new URL(request.url, "http://local").pathname).split("/").filter(Boolean)); } catch { path = undefined; }
  const found = path !== undefined;
  if (!found) path = exact(["404.html"]);
  if (path === undefined) return void response.writeHead(404).end();
  response.writeHead(found ? 200 : 404, { "content-type": types[extname(path)] ?? "application/octet-stream", "content-length": statSync(path).size, "cache-control": "max-age=600", ...(mode === "--encode" && path.endsWith(".gz.bin") ? { "content-encoding": "gzip" } : {}) });
  if (request.method === "HEAD") return void response.end();
  createReadStream(path).pipe(response);
});
server.listen(Number(process.env.SEMIO_TRIAL_PORT ?? 6065), "127.0.0.1", () => writeFileSync(portFile, `${server.address().port} ${process.pid}\n`));
for (const signal of ["SIGINT", "SIGTERM"]) process.once(signal, () => { server.closeAllConnections(); server.close(() => process.exit()); });
