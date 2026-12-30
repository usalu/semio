import { createServer } from "node:http";
import { open, readFile, realpath } from "node:fs/promises";
import { extname, join, relative, resolve, sep } from "node:path";
import { pipeline } from "node:stream/promises";

const mime = {
  ".html": "text/html", ".js": "text/javascript", ".mjs": "text/javascript", ".css": "text/css",
  ".wasm": "application/wasm", ".json": "application/json", ".svg": "image/svg+xml", ".png": "image/png",
  ".jpg": "image/jpeg", ".jpeg": "image/jpeg", ".webp": "image/webp", ".ico": "image/x-icon",
  ".woff": "font/woff", ".woff2": "font/woff2", ".ttf": "font/ttf",
};

/** 🛰️ Serves only the staged static site during release qualification. */
export function createReleasePreviewServer(site, { managedOnly = false } = {}) {
  const root = resolve(site);
  return createServer(async (request, response) => {
    if (request.method !== "GET" && request.method !== "HEAD") {
      response.writeHead(405, { Allow: "GET, HEAD" }).end();
      return;
    }
    try {
      const path = resolve(root, "." + decodeURIComponent(new URL(request.url, "http://localhost").pathname));
      if (path !== root && !path.startsWith(root + sep)) throw new Error("invalid path");
      const requested = path === root ? join(root, "index.html") : path;
      const file = managedOnly ? await managedFile(root, requested) : requested;
      const handle = await open(file, "r");
      try {
        const info = await handle.stat();
        if (!info.isFile()) throw new Error("not a file");
        response.setHeader("content-type", mime[extname(file)] ?? "application/octet-stream");
        response.setHeader("content-length", info.size);
        if (request.method === "HEAD") response.end();
        else await pipeline(handle.createReadStream(), response);
      } finally {
        await handle.close();
      }
    } catch {
      if (response.destroyed) return;
      if (response.headersSent) response.destroy();
      else response.writeHead(404).end();
    }
  });
}

async function managedFile(root, requested) {
  const entry = relative(root, requested).split(sep)[0];
  if (entry.startsWith(".") && entry !== ".nojekyll") throw new Error("not a managed site file");
  const manifest = join(root, "site-release.json");
  const physicalRoot = await realpath(root);
  const actual = await realpath(requested);
  if (!actual.startsWith(physicalRoot + sep) || relative(physicalRoot, actual).split(sep)[0] !== entry) {
    throw new Error("not a managed site file");
  }
  if (entry === "site-release.json") return actual;
  const { entries } = JSON.parse(await readFile(manifest, "utf8"));
  if (!Array.isArray(entries) || !entries.includes(entry)) throw new Error("not a managed site file");
  return actual;
}
