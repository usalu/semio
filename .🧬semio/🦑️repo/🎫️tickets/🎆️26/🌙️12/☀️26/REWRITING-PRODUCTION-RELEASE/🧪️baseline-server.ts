import { resolve, sep } from "node:path";
const directory = process.argv[2];
if (!directory) throw Error("Usage: baseline-server.ts <site-root> [port]");
const root = resolve(directory);
const port = Number(process.argv[3] ?? 60842);
if (!Number.isInteger(port) || port < 0 || port > 65535) throw Error("A valid loopback port is required");
const server = Bun.serve({ hostname: "127.0.0.1", port, async fetch(request) {
  const pathname = decodeURIComponent(new URL(request.url).pathname);
  const file = resolve(root, "." + pathname, ...(pathname.endsWith("/") ? ["index.html"] : []));
  if (file !== root && !file.startsWith(root + sep)) return new Response("Forbidden", { status: 403 });
  const body = Bun.file(file);
  if (await body.exists()) return new Response(body);
  if (request.headers.get("accept")?.includes("text/html")) {
    const recovery = Bun.file(resolve(root, "404.html"));
    if (await recovery.exists()) return new Response(recovery, { status: 404 });
  }
  return new Response("Not found", { status: 404 });
} });
console.log("Serving " + root + " at " + server.url.origin);
