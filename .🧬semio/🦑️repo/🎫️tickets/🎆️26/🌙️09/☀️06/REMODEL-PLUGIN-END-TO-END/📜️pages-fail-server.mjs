/** 🧨️ pages-server.mjs whose files matching a pattern fail while the mode file says so: "500", "404" or "abort" (a body cut off midway). Usage: bun pages-fail-server.mjs <folder> <port> <mode file> */
import { join, normalize } from "node:path";
const [folder, port, mode] = process.argv.slice(2);
Bun.serve({ port: Number(port), hostname: "127.0.0.1", async fetch(request) {
  const path = normalize(decodeURIComponent(new URL(request.url).pathname));
  const file = Bun.file(join(folder, path.endsWith("/") ? `${path}index.html` : path));
  const failure = path.endsWith("_component.core.wasm.gz.bin") ? (await Bun.file(mode).text().catch(() => "")).trim() : "";
  if (failure) console.log(`${failure} ${path}`);
  if (failure === "404" || failure === "500") return new Response("", { status: Number(failure) });
  if (failure === "abort") return new Response(new ReadableStream({ async start(controller) { controller.enqueue(new Uint8Array(await file.slice(0, 1 << 20).arrayBuffer())); await Bun.sleep(500); controller.error(new Error("cut")); } }), { headers: { "content-type": "application/octet-stream" } });
  if (await file.exists()) return new Response(file, { headers: { "content-type": path.endsWith(".mjs") || path.endsWith(".js") ? "text/javascript" : file.type } });
  return new Response(Bun.file(join(folder, "404.html")), { status: 404, headers: { "content-type": "text/html" } });
} });
