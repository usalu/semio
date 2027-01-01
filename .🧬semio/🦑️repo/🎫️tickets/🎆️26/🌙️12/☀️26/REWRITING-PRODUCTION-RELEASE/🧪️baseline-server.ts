import { resolve, sep } from "node:path";

export function serveBaselineSite(root: string, port: number, managed?: ReadonlySet<string>) {
  async function file(path: string) {
    if (managed && !managed.has(path)) return;
    const candidate = resolve(root, path);
    if (!candidate.startsWith(root + sep)) return;
    const body = Bun.file(candidate);
    return await body.exists() ? body : undefined;
  }

  return Bun.serve({ hostname: "127.0.0.1", port, async fetch(request) {
    let path: string;
    try {
      path = decodeURIComponent(new URL(request.url).pathname).slice(1);
    } catch {
      return new Response("Malformed request path", { status: 400 });
    }
    if (path.includes("\\") || path.split("/").includes("..")) return new Response("Forbidden", { status: 403 });
    if (path === "" || path.endsWith("/")) path += "index.html";
    const body = await file(path);
    if (body) return new Response(body);
    if (request.headers.get("accept")?.includes("text/html")) {
      const recovery = await file("404.html");
      if (recovery) return new Response(recovery, { status: 404 });
    }
    return new Response("Not found", { status: 404 });
  } });
}

if (import.meta.main) {
  const directory = process.argv[2];
  if (!directory) throw Error("Usage: baseline-server.ts <site-root> [port]");
  const root = resolve(directory);
  const port = Number(process.argv[3] ?? 60842);
  if (!Number.isInteger(port) || port < 0 || port > 65535) throw Error("A valid loopback port is required");
  const server = serveBaselineSite(root, port);
  console.log("Serving " + root + " at " + server.url.origin);
}
