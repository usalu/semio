/** 📡️ Serves a verified Lowpoly release candidate over loopback for browser tests. */
import { realpathSync } from "node:fs";
import { realpath } from "node:fs/promises";
import { resolve, sep } from "node:path";

function acceptsGzip(header: string | null): boolean {
  const qualities = new Map((header ?? "").split(",").map(entry => {
    const [encoding, ...parameters] = entry.toLowerCase().split(";");
    const quality = parameters.map(parameter => parameter.trim()).find(parameter => parameter.startsWith("q="));
    return [encoding!.trim(), quality === undefined ? 1 : Number(quality.slice(2))] as const;
  }));
  return (qualities.get("gzip") ?? qualities.get("*") ?? 0) > 0;
}

/** 🌐️ Starts a scoped static server. Port zero selects an available loopback port. */
export function startLowpolyStatic(directory: string, port = 6079) {
  const root = realpathSync(directory);
  return Bun.serve({
    port,
    hostname: "127.0.0.1",
    async fetch(request) {
      if (request.method !== "GET" && request.method !== "HEAD") {
        return new Response(null, { status: 405, headers: { allow: "GET, HEAD" } });
      }
      let path: string;
      try {
        path = decodeURIComponent(new URL(request.url).pathname);
      } catch {
        return new Response(null, { status: 400 });
      }
      if (path.includes("\\") || path.includes("\0")) return new Response(null, { status: 400 });
      const relative = path.slice(1) + (path.endsWith("/") ? "index.html" : "");
      const contained = async (name: string) => {
        const actual = await realpath(resolve(root, name)).catch(() => undefined);
        if (!actual?.startsWith(root + sep)) return undefined;
        const file = Bun.file(actual);
        return (await file.exists()) ? file : undefined;
      };
      const target = await contained(relative);
      const file = target ?? await contained("404.html");
      const status = target ? 200 : 404;
      if (!file) return new Response(null, { status });
      const headers = new Headers({ "content-type": file.type || "application/octet-stream", "cache-control": "max-age=0, must-revalidate" });
      const compression = /^(?:text\/|application\/(?:json|javascript|wasm)\b|image\/svg\+xml\b)/i;
      const compressible = file.size >= 256 && compression.test(file.type)
        && !/\.(?:gz|br|part)$/i.test(file.name ?? relative);
      const gzip = compressible && acceptsGzip(request.headers.get("accept-encoding"));
      if (compressible) headers.set("vary", "Accept-Encoding");
      if (gzip) headers.set("content-encoding", "gzip");
      else headers.set("content-length", String(file.size));
      const body = request.method === "HEAD" ? null : gzip
        ? file.stream().pipeThrough(new CompressionStream("gzip"))
        : file;
      return new Response(body, { status, headers });
    },
  });
}

if (import.meta.main) {
  const directory = process.argv[2];
  const port = Number(process.argv[3] ?? 6079);
  if (!directory || !Number.isInteger(port) || port < 0 || port > 65_535) {
    throw new Error("Usage: lowpoly-static.ts <candidate-folder> [<port>]");
  }
  const server = startLowpolyStatic(directory, port);
  console.log(`http://127.0.0.1:${server.port}/ ${resolve(directory)}`);
}
