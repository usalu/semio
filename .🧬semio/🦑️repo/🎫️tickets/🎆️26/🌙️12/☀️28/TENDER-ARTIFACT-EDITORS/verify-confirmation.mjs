import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { basename, dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { createServer } from "node:http";
import { createRequire } from "node:module";

const ticket = dirname(fileURLToPath(import.meta.url));
const generated = resolve(ticket, "🗑️generated");
const root = resolve(process.argv[2] || resolve(generated, "current"));
const output = resolve(generated, "confirm-browser");
const {prepareOrder}=await import(resolve("inspection.ts"));
const cases=JSON.parse(await readFile(resolve("🧪️tests/cases.json")));
const order=JSON.parse(await readFile(resolve("🧪️tests/order-exchange.json")));
const source=Buffer.from(prepareOrder(cases.document,order));
await mkdir(output, { recursive: true });
const { chromium } = createRequire(resolve("build.mjs"))("playwright");
const server = createServer(async (req, res) => {
  try {
    const name = basename(new URL(req.url, "http://localhost").pathname) || "index.html";
    const mime = { html: "text/html", js: "text/javascript", css: "text/css", json: "application/json", webmanifest: "application/manifest+json", svg: "image/svg+xml", txt: "text/plain" }[name.split(".").pop()];
    if (!mime) throw Error("Unsupported asset");
    res.setHeader("Content-Type", mime);
    res.end(await readFile(resolve(root, name)));
  } catch { res.writeHead(404).end(); }
});
await new Promise(r => server.listen(0, "127.0.0.1", r));
const browser = await chromium.launch({ channel: "chrome" });
try {
  for (const locale of ["en-US", "de-CH"]) {
    const context = await browser.newContext({ locale, viewport: { width: 390, height: 844 }, acceptDownloads: true });
    const page = await context.newPage();
    page.setDefaultTimeout(15000);
    try {
      await page.goto(`http://127.0.0.1:${server.address().port}/`);
      await page.waitForFunction(()=>navigator.serviceWorker.controller!==null);
      await context.setOffline(true);
      await page.reload();
      await page.locator("#file").setInputFiles({ name: "direct.x86", mimeType: "application/xml", buffer: source });
      await page.locator("[data-action=confirmorder]").click();
      await page.locator("[data-order-editor]").waitFor();
      assert.doesNotMatch(await page.locator("dialog").innerText(),/X86/);
      assert.match(await page.locator("dialog h2").first().innerText(), /X87/i);
      await page.locator("[data-action=generate-order]").click();
      const take = async (selector, suffix) => {
        const [download] = await Promise.all([page.waitForEvent("download"), page.locator(selector).click()]);
        assert.ok(download.suggestedFilename().toLowerCase().endsWith(suffix), download.suggestedFilename());
        const bytes = await readFile(await download.path());
        assert.ok(bytes.length > 0);
        await writeFile(resolve(output, `${locale}-${suffix}`), bytes);
        return bytes;
      };
      const x87 = await take("[data-action=download-order]", ".x87");
      assert.match(x87.toString(), /<DP>87<\/DP>/);
      await page.locator("[data-action=standard-order]").click();
      const standard = await take("[data-action=plain-order]", "standard.x87");
      assert.match(standard.toString(), /<DP>87<\/DP>/);
      await take("[data-action=package-order]", ".tender.zip");
      for (const kind of ["pdf", "layout"]) {
        await page.locator(`[data-action=${kind}-order]`).click();
        await page.locator("#proof .sheet").first().waitFor();
        await take("[data-action=publication-order]", kind === "pdf" ? ".pdf" : ".layout.json");
      }
      await page.locator("dialog [data-action=close]").click();
      await page.locator("#file").setInputFiles({ name: "confirmation.x87", mimeType: "application/xml", buffer: x87 });
      assert.match(await page.locator("#orderDetails").innerText(), /X87/i);
      await page.locator("[data-action=editorder]").waitFor({ state: "visible" });
      console.log(`${locale}: confirmation journey passed`);
    } finally { await context.close(); }
  }
} finally { await browser.close(); server.close(); }
