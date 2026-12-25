/** 📡️ Serves a published site folder as GitHub Pages does: no isolation headers, gzip for text and wasm, 404.html for unknown addresses. Usage: bun lowpoly-static.ts <folder> [<port>] */
import { join, normalize } from "node:path";
const root = process.argv[2]!, port = Number(process.argv[3] ?? 6079);
Bun.serve({ port, hostname: "127.0.0.1", async fetch(request) {
  const path = decodeURIComponent(new URL(request.url).pathname);
  const file = Bun.file(join(root, normalize(path.endsWith("/") ? path + "index.html" : path)));
  if (!(await file.exists())) return new Response(Bun.file(join(root, "404.html")), { status: 404 });
  return new Response(file, { headers: { "cache-control": "max-age=0, must-revalidate" } });
} });
console.log(`http://127.0.0.1:${port}/ ${root}`);
