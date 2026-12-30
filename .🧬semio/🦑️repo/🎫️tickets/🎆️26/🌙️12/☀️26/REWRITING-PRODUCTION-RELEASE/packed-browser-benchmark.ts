import { chromium } from "playwright";
import { resolve, sep } from "node:path";
const root = "/Users/ueli/Documents/rewrite.semio-tech.com";
const manifest = await Bun.file(root + "/🧾️packed.json").json();
const file = manifest.files.find((entry: any) => entry.path.includes("trinity"));
const slices = new Map<string, Blob>();
const parts: any[] = [];
for (const part of file.parts) {
  const source = Bun.file(root + "/" + part.path);
  for (let at = 0; at < part.bytes; at += 4 * 1024 * 1024) {
    const body = source.slice(at, Math.min(at + 4 * 1024 * 1024, part.bytes));
    const path = file.path + ".v4." + String(parts.length).padStart(3, "0");
    const sha256 = new Bun.CryptoHasher("sha256").update(await body.arrayBuffer()).digest("hex");
    slices.set("/" + path, body);
    parts.push({ path, bytes: body.size, sha256 });
  }
}
const virtual = { ...manifest, files: manifest.files.map((entry: any) => entry === file ? { ...file, parts } : entry) };
const rate = 20_000_000 / 8, chunkBytes = 65536;
let mode = "", nextSlot = 0, transferred = 0, partRequests = 0, firstPartAt = 0, lastPartAt = 0, lastByteAt = 0;
const server = Bun.serve({ hostname: "127.0.0.1", port: 0, async fetch(request) {
  const pathname = decodeURIComponent(new URL(request.url).pathname);
  if (pathname === "/🧾️packed.json") return Response.json(mode === "virtual4" ? virtual : manifest);
  const path = resolve(root, "." + pathname, ...(pathname.endsWith("/") ? ["index.html"] : []));
  if (path !== root && !path.startsWith(root + sep)) return new Response("Forbidden", { status: 403 });
  const disk = Bun.file(path), source = mode === "virtual4" && slices.has(pathname) ? slices.get(pathname)! : disk;
  if (source === disk && !(await disk.exists())) return new Response("Not found", { status: 404 });
  if (!pathname.includes(".core.wasm.gz.") && !pathname.includes(".core.wasm.v4.")) return new Response(source);
  partRequests++;
  if (!firstPartAt) firstPartAt = performance.now();
  lastPartAt = performance.now();
  let position = 0;
  const stream = new ReadableStream({ async pull(controller) {
    if (position >= source.size) { controller.close(); return; }
    const size = Math.min(chunkBytes, source.size - position), start = Math.max(performance.now(), nextSlot);
    nextSlot = start + size / rate * 1000;
    await new Promise(resolve => setTimeout(resolve, Math.max(0, nextSlot - performance.now())));
    const bytes = new Uint8Array(await source.slice(position, position + size).arrayBuffer());
    position += size; transferred += size; lastByteAt = performance.now();
    controller.enqueue(bytes);
  } });
  return new Response(stream, { headers: { "Content-Type": "application/octet-stream", "Content-Length": String(source.size) } });
} });
const browser = await chromium.launch({ channel: "chrome", headless: true });
console.log(JSON.stringify({ chrome: browser.version(), rateBytesPerSecond: rate, chunkBytes, parts8: file.parts.length, parts4: parts.length }));
try {
  for (const setting of ["original8", "virtual4", "virtual4", "original8"]) {
    mode = setting; nextSlot = 0; transferred = partRequests = firstPartAt = lastPartAt = lastByteAt = 0;
    const context = await browser.newContext({ locale: "en-US" }), page = await context.newPage();
    const start = performance.now();
    try {
      await page.goto(server.url.href, { waitUntil: "domcontentloaded", timeout: 60000 });
      await page.getByText("Finished after 1 step.", { exact: true }).waitFor({ timeout: 60000 });
      await page.getByRole("button", { name: /Apply/i }).first().waitFor({ state: "visible", timeout: 10000 });
      const applyEnabled = await page.getByRole("button", { name: /Apply/i }).first().isEnabled();
      if (!applyEnabled) throw new Error("Apply is disabled");
      console.log(JSON.stringify({ mode, readyMs: performance.now() - start, applyEnabled, partRequests, transferred, firstPartMs: firstPartAt - start, lastRequestMs: lastPartAt - start, lastByteMs: lastByteAt - start, actualTransferMbps: transferred * 8 / (lastByteAt - firstPartAt) / 1000 }));
    } catch (error) { console.log(JSON.stringify({ mode, error: String(error), transferred, partRequests, buttons: await page.getByRole("button").allTextContents(), titles: await page.locator("[title]").evaluateAll(nodes => nodes.map(node => node.getAttribute("title"))) })); break; }
    finally { await context.close(); }
  }
} finally { await browser.close(); server.stop(true); }
