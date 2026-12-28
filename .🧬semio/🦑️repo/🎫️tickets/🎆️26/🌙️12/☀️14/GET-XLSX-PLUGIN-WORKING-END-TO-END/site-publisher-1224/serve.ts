/** 🗄️ Serves a published folder like GitHub Pages: folders answer index.html, unknown paths 404.html, text and wasm are gzipped; logs the bytes sent. */
import { appendFileSync, existsSync, statSync } from "node:fs";
import { join, normalize, sep } from "node:path";

const root = process.argv[2]!, port = Number(process.argv[3]), log = process.argv[4]!;
const compressible = /\.(?:html|js|mjs|css|json|wasm|svg|txt)$/u, held = new Map<string, Uint8Array>();
const server = Bun.serve({
  hostname: "127.0.0.1",
  port,
  async fetch(request) {
    const pathname = new URL(request.url).pathname;
    let path = join(root, normalize(decodeURIComponent(pathname)));
    if (path !== root && !path.startsWith(root + sep)) path = join(root, "404.html");
    if (existsSync(path) && statSync(path).isDirectory()) path = join(path, "index.html");
    const found = existsSync(path), served = found ? path : join(root, "404.html"), file = Bun.file(served);
    const isReceipt = pathname === "/.semio-site.json";
    const gzip = !isReceipt && compressible.test(served) && (request.headers.get("accept-encoding") ?? "").includes("gzip");
    if (gzip && !held.has(served)) held.set(served, Bun.gzipSync(new Uint8Array(await file.arrayBuffer())));
    const body = gzip ? held.get(served)! : file;
    appendFileSync(log, `${found ? 200 : 404} ${gzip ? (body as Uint8Array).byteLength : file.size} ${pathname}\n`);
    return new Response(body, { status: found ? 200 : 404, headers: { "content-type": file.type, "cache-control": isReceipt ? "no-store" : "max-age=600", ...(gzip ? { "content-encoding": "gzip" } : {}) } });
  },
});
console.log(server.url.href);
