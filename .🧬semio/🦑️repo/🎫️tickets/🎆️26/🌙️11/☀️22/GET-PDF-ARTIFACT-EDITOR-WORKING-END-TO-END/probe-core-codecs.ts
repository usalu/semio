/** 🗜️ Prints which `DecompressionStream` formats the journey browser has, and whether the served `stdio-pdf` core compiles while it downloads
 * (50 Mbit/s): download alone, compile alone, and the product's fetch, inflate and `compileStreaming` pipeline. Usage: `repo <this file>` with the site on 6262. */
import { chromium } from "./journey-kit.ts";

const browser = await chromium.launch(), page = await browser.newPage();
await page.goto("http://127.0.0.1:6262/blank");
const session = await page.context().newCDPSession(page);
await session.send("Network.enable");
await session.send("Network.setCacheDisabled", { cacheDisabled: true });
const formats = await page.evaluate(() => ["gzip", "deflate", "brotli", "br", "zstd"].map(format => { try { new DecompressionStream(format as CompressionFormat); return `${format}: yes`; } catch { return `${format}: no`; } }));
console.log("DecompressionStream", browser.version(), formats.join(", "));
const measure = () => page.evaluate(async () => {
  const url = "/🔌️plugin-modules/📘️stdio-pdf/semio_hub_stdio_pdf_component.core.wasm.gz.bin";
  const inflate = async () => (await fetch(url)).body!.pipeThrough(new DecompressionStream("gzip"));
  const timed = async (work: () => Promise<unknown>) => { const start = performance.now(); await work(); return Math.round(performance.now() - start); };
  const download = await timed(async () => (await fetch(url)).arrayBuffer());
  const bytes = await new Response(await inflate()).arrayBuffer();
  const compile = await timed(() => WebAssembly.compile(bytes));
  const streamed = await timed(async () => WebAssembly.compileStreaming(new Response(await inflate(), { headers: { "Content-Type": "application/wasm" } })));
  return { download, compile, streamed };
});
console.log("loopback", JSON.stringify(await measure()));
await session.send("Network.emulateNetworkConditions", { offline: false, latency: 20, downloadThroughput: 50e6 / 8, uploadThroughput: 10e6 / 8 });
console.log("50 Mbit/s", JSON.stringify(await measure()));
await browser.close();
