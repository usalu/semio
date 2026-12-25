/** 📏️ Serves a folder like GitHub Pages, logs every request with its bytes, optionally caps the shared bandwidth and injects a probe that marks the usable first screen. Usage: [MBIT=20] bun load-server.mjs <folder> <port> <log> */
import { appendFileSync } from "node:fs";
import { join, normalize } from "node:path";
const [folder, port, log] = process.argv.slice(2);
const rate = Number(process.env.MBIT ?? 0) * 125_000;
let free = 0;
const probe = `<script>(function(){var o=new MutationObserver(function(){var b=document.body;if(b&&b.textContent.indexOf("Nothing reconstructed yet")>=0){window.__usableAt=performance.now();o.disconnect()}});o.observe(document.documentElement,{subtree:true,childList:true,characterData:true})})();</script>`;
const throttle = (bytes) => new ReadableStream({ type: "direct", async pull(controller) {
  for (let offset = 0; offset < bytes.length; offset += 32768) {
    const chunk = bytes.subarray(offset, offset + 32768), now = performance.now();
    free = Math.max(free, now) + (chunk.length / rate) * 1000;
    await Bun.sleep(free - now);
    controller.write(chunk);
    await controller.flush();
  }
  controller.close();
} });
Bun.serve({ port: Number(port), hostname: "127.0.0.1", idleTimeout: 255, async fetch(request) {
  const path = normalize(decodeURIComponent(new URL(request.url).pathname));
  let file = Bun.file(join(folder, path.endsWith("/") ? `${path}index.html` : path));
  const found = await file.exists();
  if (!found) file = Bun.file(join(folder, "404.html"));
  appendFileSync(log, `${Date.now()}\t${found ? 200 : 404}\t${file.size}\t${path}\n`);
  let bytes = new Uint8Array(await file.arrayBuffer());
  const type = path.endsWith(".mjs") || path.endsWith(".js") ? "text/javascript" : file.type;
  if (type.startsWith("text/html")) bytes = new TextEncoder().encode(new TextDecoder().decode(bytes).replace("<head>", `<head>${probe}`));
  return new Response(rate ? throttle(bytes) : bytes, { status: found ? 200 : 404, headers: { "content-type": type, "content-length": String(bytes.length) } });
} });
