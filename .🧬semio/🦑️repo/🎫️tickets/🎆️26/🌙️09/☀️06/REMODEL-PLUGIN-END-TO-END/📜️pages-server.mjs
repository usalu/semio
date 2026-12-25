/** 🌐️ Serves a folder the way GitHub Pages does: files only, 404.html for the rest, no headers of its own. Usage: bun pages-server.mjs <folder> <port> */
import { join, normalize } from "node:path";
const [folder, port] = process.argv.slice(2);
Bun.serve({ port: Number(port), hostname: "127.0.0.1", async fetch(request) {
  const path = normalize(decodeURIComponent(new URL(request.url).pathname));
  const file = Bun.file(join(folder, path.endsWith("/") ? `${path}index.html` : path));
  if (await file.exists()) return new Response(file, { headers: { "content-type": path.endsWith(".mjs") || path.endsWith(".js") ? "text/javascript" : file.type } });
  console.log(`404 ${path}`);
  return new Response(Bun.file(join(folder, "404.html")), { status: 404, headers: { "content-type": "text/html" } });
} });
