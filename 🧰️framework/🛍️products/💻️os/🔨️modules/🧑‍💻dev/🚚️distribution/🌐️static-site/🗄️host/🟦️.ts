/** 🗄️ A local stand-in for GitHub Pages: the same kinds of content types, gzip for compressible ones, `404.html` with status 404, case-sensitive paths and no isolation headers.
 * @see https://docs.github.com/en/pages */
import { readdir, readFile, stat } from "node:fs/promises";
import { createServer, type Server } from "node:http";
import { extname, join, resolve } from "node:path";
import { gzipSync } from "node:zlib";
import { enterScriptProcessServiceV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

const TYPES: Readonly<Record<string, string>> = { ".html": "text/html; charset=utf-8", ".js": "application/javascript; charset=utf-8", ".mjs": "application/javascript; charset=utf-8", ".css": "text/css; charset=utf-8", ".json": "application/json; charset=utf-8", ".wasm": "application/wasm", ".svg": "image/svg+xml", ".png": "image/png", ".ico": "image/x-icon", ".woff2": "font/woff2", ".txt": "text/plain; charset=utf-8", ".md": "text/markdown; charset=utf-8" };
const COMPRESSED = /^(text\/|application\/(javascript|json|wasm)|image\/svg)/u;

/** 🔎️ A file only under its exactly spelled name, as a case-sensitive host answers. */
async function exact(root: string, segments: readonly string[]): Promise<string | undefined> {
  let current = root;
  for (const segment of segments) {
    if (!segment || segment === "." || segment === ".." || segment === ".git") return undefined;
    const names = await readdir(current).catch(() => [] as string[]);
    if (!names.includes(segment)) return undefined;
    current = join(current, segment);
  }
  return current;
}

export async function serveStaticSite(folder: string, port = 0): Promise<Readonly<{ server: Server; origin: string }>> {
  const root = resolve(folder), file = async (path: string | undefined): Promise<string | undefined> => path && (await stat(path)).isFile() ? path : undefined;
  const server = createServer(async (request, response) => {
    if (request.method !== "GET" && request.method !== "HEAD") { response.writeHead(405); return response.end(); }
    let segments: string[];
    try { segments = new URL(request.url ?? "/", "http://localhost").pathname.split("/").slice(1).map(decodeURIComponent); } catch { response.writeHead(400); return response.end(); }
    if (segments.at(-1) === "") segments.pop();
    const found = await exact(root, segments);
    let status = 200, path = await file(found && (await stat(found)).isDirectory() ? await exact(root, [...segments, "index.html"]) : found);
    if (!path) { status = 404; path = await file(await exact(root, ["404.html"])); }
    if (!path) { response.writeHead(404); return response.end("404"); }
    const type = TYPES[extname(path).toLowerCase()] ?? "application/octet-stream";
    let body: Buffer = await readFile(path);
    const headers: Record<string, string | number> = { "content-type": type, "cache-control": "max-age=600" };
    if (COMPRESSED.test(type) && /\bgzip\b/u.test(String(request.headers["accept-encoding"] ?? ""))) { body = gzipSync(body); headers["content-encoding"] = "gzip"; headers["vary"] = "Accept-Encoding"; }
    headers["content-length"] = body.length;
    response.writeHead(status, headers);
    response.end(request.method === "HEAD" ? undefined : body);
  });
  await new Promise<void>(ready => server.listen(port, "127.0.0.1", ready));
  const address = server.address();
  return { server, origin: `http://127.0.0.1:${typeof address === "object" && address ? address.port : port}` };
}

/** 🛎️ Serves until `stop` aborts. The process declares itself a service meanwhile, so the watchdog does not take its silence for a stall. */
export async function holdStaticSite(folder: string, port: number, stop: AbortSignal, ready: (origin: string) => void): Promise<void> {
  const leave = enterScriptProcessServiceV1();
  try {
    const { server, origin } = await serveStaticSite(folder, port);
    ready(origin);
    if (!stop.aborted) await new Promise<void>(stopped => stop.addEventListener("abort", () => stopped(), { once: true }));
    server.closeAllConnections();
    await new Promise<void>(closed => server.close(() => closed()));
  } finally { leave(); }
}
