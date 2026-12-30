import { expect, test } from "bun:test";
import { resolve } from "node:path";
import { chromium } from "playwright";

const owner = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🪟️notice/🟦️.ts");
const { unsupportedBrowserScriptV1, UNSUPPORTED_BROWSER_TEXTS_V1 } = await import(owner);

test("the generated classic bootstrap refuses a worker that reads its options then throws", async () => {
  const script = unsupportedBrowserScriptV1();
  const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) {
    const mode = new URL(request.url).pathname;
    const synthetic = mode === "/refuse" ? `<script>window.workerOptionRead = false; window.Worker = class { constructor(url, options) { window.workerOptionRead = options.type === "module"; throw new Error("creation denied"); } };</script>` : "";
    return new Response(`<!doctype html><html lang="en"><head>${synthetic}<script>${script}</script></head><body></body></html>`, { headers: { "content-type": "text/html" } });
  } });
  const browser = await chromium.launch({ channel: "chrome" });
  try {
    const page = await browser.newPage({ locale: "en-US" });
    const failures: string[] = [];
    page.on("pageerror", error => failures.push(error.message));
    await page.goto(new URL("/native", server.url).href);
    const capabilities = await page.evaluate(() => {
      let moduleWorker = false;
      try { new Worker("data:text/javascript,", { get type() { moduleWorker = true; return "module"; } }).terminate(); } catch { moduleWorker = false; }
      return { moduleWorker, suspending: typeof (WebAssembly as any).Suspending, promising: typeof (WebAssembly as any).promising, streaming: typeof WebAssembly.compileStreaming, decompress: typeof DecompressionStream };
    });
    console.log("native capabilities:", JSON.stringify(capabilities));
    expect(capabilities).toEqual({ moduleWorker: true, suspending: "function", promising: "function", streaming: "function", decompress: "function" });
    expect(await page.locator("[data-semio=unsupported-browser]").count()).toBe(0);
    expect(await page.locator("html").getAttribute("data-semio-browser-support")).toBeNull();
    await page.goto(new URL("/refuse", server.url).href);
    expect(await page.evaluate(() => (window as any).workerOptionRead)).toBe(true);
    const alert = page.getByRole("alert"); await alert.waitFor({ state: "visible" });
    expect(await alert.locator("p[lang=en]").textContent()).toBe(UNSUPPORTED_BROWSER_TEXTS_V1.en);
    expect(await page.locator("html").getAttribute("data-semio-browser-support")).toBe("none");
    expect(await page.locator("[data-semio=unsupported-browser]").count()).toBe(1);
    expect(failures).toEqual([]);
  } finally { await browser.close(); server.stop(true); }
}, 30_000);
