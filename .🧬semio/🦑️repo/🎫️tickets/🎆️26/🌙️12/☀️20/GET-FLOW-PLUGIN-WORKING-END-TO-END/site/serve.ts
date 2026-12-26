/** 🌐️ A local stand-in for GitHub Pages: `repo <this file> <folder> [port]`. Same kinds of MIME types, gzip for compressible types, `404.html` with status 404, case-sensitive paths, no isolation headers. */
import { createHash } from "node:crypto";
import { createServer } from "node:http";
import { lstat, readFile, readdir, stat } from "node:fs/promises";
import type { AddressInfo } from "node:net";
import { extname, join, relative, resolve, sep } from "node:path";
import { promisify } from "node:util";
import { gzip } from "node:zlib";

const TYPES: Record<string, string> = { ".html": "text/html; charset=utf-8", ".js": "application/javascript; charset=utf-8", ".mjs": "application/javascript; charset=utf-8", ".css": "text/css; charset=utf-8", ".json": "application/json; charset=utf-8", ".wasm": "application/wasm", ".svg": "image/svg+xml", ".png": "image/png", ".jpg": "image/jpeg", ".ico": "image/x-icon", ".woff": "font/woff", ".woff2": "font/woff2", ".ttf": "font/ttf", ".txt": "text/plain; charset=utf-8", ".md": "text/markdown; charset=utf-8" };
const COMPRESSED = /^(text\/|application\/(javascript|json|wasm)|image\/svg)/u;
const compress = promisify(gzip);

/** 🔎️ Finds a file only under its exact spelled name, because the host's file system is case sensitive. */
async function exact(root: string, segments: string[], pinned: boolean): Promise<string | null> {
  let current = root;
  for (const segment of segments) {
    if (segment === "" || segment === "." || segment === ".." || segment === ".git") return null;
    let names: string[];
    try { names = await readdir(current); } catch { return null; }
    const name = names.find((entry) => entry === segment);
    if (name === undefined) return null;
    current = join(current, name);
    if (pinned && (await lstat(current)).isSymbolicLink()) return null;
  }
  return current;
}

/** 🔐️ Serves a Pages candidate and verifies the exact bytes sent for every pinned path. */
export async function serveFlowSiteV1(folder: string, port = 0, files?: ReadonlyMap<string, string>) {
  const root = resolve(folder);
  const locate = (segments: string[]) => exact(root, segments, files !== undefined);
  const keyOf = (path: string) => relative(root, path).split(sep).join("/");
  const server = createServer(async (request, response) => {
    if (request.method !== "GET" && request.method !== "HEAD") { response.writeHead(405); return response.end(); }
    const url = new URL(request.url ?? "/", "http://localhost");
    let segments: string[];
    try { segments = url.pathname.split("/").slice(1).map(decodeURIComponent); } catch { response.writeHead(400); return response.end(); }
    try {
      const directory = segments.at(-1) === "";
      if (directory) segments.pop();
      let path = await locate(segments), status = 200;
      if (path !== null && (await stat(path)).isDirectory()) {
        if (!directory && url.pathname !== "/") { response.writeHead(301, { location: `${url.pathname}/${url.search}` }); return response.end(); }
        path = await locate([...segments, "index.html"]);
      }
      const expectedPath = (directory ? [...segments, "index.html"] : segments).join("/");
      if (path === null && files?.has(expectedPath)) throw new Error(`${expectedPath} is missing from the pinned publication`);
      if (path === null || (files && !files.has(keyOf(path))) || !(await stat(path)).isFile()) {
        status = 404;
        path = await locate(["404.html"]);
      }
      if (path === null || (files && !files.has(keyOf(path)))) { response.writeHead(404); return response.end("404"); }
      const type = TYPES[extname(path).toLowerCase()] ?? "application/octet-stream";
      let body = await readFile(path);
      const digest = createHash("sha256").update(body).digest("hex");
      if (files && digest !== files.get(keyOf(path))) throw new Error(`${keyOf(path)} differs from the publication receipt`);
      const headers: Record<string, string | number> = { "content-type": type, "cache-control": "max-age=600", etag: `"${digest}"` };
      if (COMPRESSED.test(type) && /\bgzip\b/u.test(String(request.headers["accept-encoding"] ?? ""))) {
        body = await compress(body);
        headers["content-encoding"] = "gzip";
        headers.vary = "Accept-Encoding";
      }
      headers["content-length"] = body.length;
      response.writeHead(status, headers);
      response.end(request.method === "HEAD" ? undefined : body);
      console.log(status, request.method, url.pathname);
    } catch (error) {
      response.writeHead(500);
      response.end(String(error instanceof Error ? error.message : error));
    }
  });
  await new Promise<void>((ready, reject) => {
    server.once("error", reject);
    server.listen(port, "127.0.0.1", ready);
  });
  const origin = new URL(`http://127.0.0.1:${(server.address() as AddressInfo).port}/`);
  console.log(`serving ${root} on ${origin}`);
  return { origin, close: () => new Promise<void>((closed, reject) => server.close((error) => error ? reject(error) : closed())) };
}

if (import.meta.main) await serveFlowSiteV1(process.argv[2] ?? ".", Number(process.argv[3] ?? 8799));
