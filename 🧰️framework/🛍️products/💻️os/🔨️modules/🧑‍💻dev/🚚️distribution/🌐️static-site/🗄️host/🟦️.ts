/** 🗄️ A local stand-in for GitHub Pages: the same kinds of content types, gzip for compressible ones, `404.html` with status 404, case-sensitive paths and no isolation headers.
 * @see https://docs.github.com/en/pages */
import { open, readdir, stat } from "node:fs/promises";
import { createServer, type Server } from "node:http";
import { extname, join, resolve } from "node:path";
import { pipeline } from "node:stream/promises";
import { createGzip } from "node:zlib";
import { enterScriptProcessServiceV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

const TYPES: Readonly<Record<string, string>> = { ".html": "text/html; charset=utf-8", ".js": "application/javascript; charset=utf-8", ".mjs": "application/javascript; charset=utf-8", ".css": "text/css; charset=utf-8", ".json": "application/json; charset=utf-8", ".wasm": "application/wasm", ".svg": "image/svg+xml", ".png": "image/png", ".ico": "image/x-icon", ".woff2": "font/woff2", ".txt": "text/plain; charset=utf-8", ".md": "text/markdown; charset=utf-8" };
const COMPRESSED = /^(text\/|application\/(javascript|json|wasm)|image\/svg)/u;

/** ⚖️ Uses the explicit gzip preference ahead of a wildcard. */
function acceptsGzip(header = ""): boolean {
  const weights = new Map<string, number>();
  for (const entry of header.toLowerCase().split(",")) {
    const [encoding, ...parameters] = entry.split(";").map(value => value.trim());
    const preference = parameters.find(value => /^q\s*=/u.test(value));
    const weight = preference?.slice(preference.indexOf("=") + 1).trim() ?? "1";
    weights.set(encoding, /^(?:0(?:\.\d{0,3})?|1(?:\.0{0,3})?)$/u.test(weight) ? Number(weight) : 0);
  }
  return (weights.get("gzip") ?? weights.get("*") ?? 0) > 0;
}

function missing(error: NodeJS.ErrnoException): undefined {
  if (error.code === "ENOENT" || error.code === "ENOTDIR") return undefined;
  throw error;
}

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
  const root = resolve(folder);
  const file = async (path: string | undefined) => {
    if (!path || !(await stat(path).catch(missing))?.isFile()) return undefined;
    const handle = await open(path, "r").catch(missing);
    if (!handle) return undefined;
    try {
      const facts = await handle.stat();
      if (facts.isFile()) return { handle, path, size: facts.size };
    } catch (error) {
      await handle.close();
      throw error;
    }
    await handle.close();
  };
  const server = createServer(async (request, response) => {
    if (request.method !== "GET" && request.method !== "HEAD") { response.writeHead(405); return response.end(); }
    let segments: string[];
    try { segments = new URL(request.url ?? "/", "http://localhost").pathname.split("/").slice(1).map(decodeURIComponent); } catch { response.writeHead(400); return response.end(); }
    if (segments.at(-1) === "") segments.pop();
    try {
      const found = await exact(root, segments);
      const directory = found && (await stat(found).catch(missing))?.isDirectory();
      const requested = await file(directory ? await exact(root, [...segments, "index.html"]) : found);
      const source = requested ?? await file(await exact(root, ["404.html"]));
      if (!source) { response.writeHead(404); return response.end("404"); }
      try {
        const type = TYPES[extname(source.path).toLowerCase()] ?? "application/octet-stream";
        const compressible = COMPRESSED.test(type), compress = compressible && acceptsGzip(request.headers["accept-encoding"]);
        const headers: Record<string, string | number> = { "content-type": type, "cache-control": "max-age=600" };
        if (compressible) headers.vary = "Accept-Encoding";
        if (compress) headers["content-encoding"] = "gzip";
        else headers["content-length"] = source.size;
        response.writeHead(requested ? 200 : 404, headers);
        if (request.method === "HEAD") return response.end();
        const body = source.handle.createReadStream({ autoClose: false });
        if (compress) await pipeline(body, createGzip(), response);
        else await pipeline(body, response);
      } finally { await source.handle.close(); }
    } catch {
      if (response.destroyed) return;
      if (response.headersSent) response.destroy();
      else response.writeHead(500).end();
    }
  });
  await new Promise<void>((ready, failed) => {
    server.once("error", failed);
    server.listen(port, "127.0.0.1", () => {
      server.off("error", failed);
      ready();
    });
  });
  const address = server.address();
  return { server, origin: `http://127.0.0.1:${typeof address === "object" && address ? address.port : port}` };
}

/** 🔌️ Stops accepting preview requests and closes any active connections. */
export function closeStaticSite(server: Server): Promise<void> {
  return new Promise<void>(closed => {
    server.close(() => closed());
    server.closeAllConnections();
  });
}

/** 🛎️ Serves until `stop` aborts. The process declares itself a service meanwhile, so the watchdog does not take its silence for a stall. */
export async function holdStaticSite(folder: string, port: number, stop: AbortSignal, ready: (origin: string) => void): Promise<void> {
  const leave = enterScriptProcessServiceV1();
  try {
    const { server, origin } = await serveStaticSite(folder, port);
    try {
      ready(origin);
      if (!stop.aborted) await new Promise<void>(stopped => stop.addEventListener("abort", () => stopped(), { once: true }));
    } finally { await closeStaticSite(server); }
  } finally { leave(); }
}
