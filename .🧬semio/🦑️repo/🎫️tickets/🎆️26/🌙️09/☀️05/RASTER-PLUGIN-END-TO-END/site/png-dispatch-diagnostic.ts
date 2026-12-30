/** 🔬️ Runs only the reload scenario and records staged PNG dispatch and both download capture paths. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { chromium, type Page } from "playwright";
import sharp from "sharp";
import { dismissIntroduction } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🎛️ui.ts";
import { serveStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { browserArgs } from "../🔬️raster-check-driver.ts";
import { emptyExample } from "./raster-release-browser.ts";
import { verifyReloadKeepsSaving } from "./raster-followup-gate.ts";
import { PNG_EXPORT_EXECUTE_SELECTOR } from "./raster-export-control.ts";

const folder = process.argv[2];
if (!folder) throw new Error("Provide the packed site");
const { server, origin } = await serveStaticSite(resolve(folder));
const browser = await chromium.launch({ headless: true, args: [...browserArgs, "--js-flags=--max-old-space-size=512 --max-semi-space-size=8"] });
try {
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1600, height: 1050 }, acceptDownloads: true });
  try {
    let harness = await readFile(new URL("./acceptance-harness.js", import.meta.url), "utf8");
    const anchor = 'if (this.download && blobs.has(this.href)) return void H.out.push([this.download, blobs.get(this.href)]);';
    assert.ok(harness.includes(anchor), "Download interception anchor changed");
    harness = harness.replace(anchor, 'if (this.download && blobs.has(this.href)) { H.out.push([this.download, blobs.get(this.href)]); return anchorClick.call(this); }');
    await context.addInitScript({ content: harness });
    const page = await context.newPage();
    page.on("download", download => console.log("NATIVE DOWNLOAD", download.suggestedFilename()));
    page.on("pageerror", error => console.log("PAGE ERROR", error.message));
    page.on("console", message => { if (["warning", "error"].includes(message.type())) console.log("CONSOLE", message.type(), message.text().slice(0, 500)); });
    await page.goto(origin, { waitUntil: "commit", timeout: 60_000 });
    await (await page.waitForFunction(() => document.querySelector("[data-semio-os-ready],[data-semio-os-error]"), undefined, { timeout: 60_000 })).dispose();
    await dismissIntroduction(page);
    let exports = 0;
    const exportPixels = async (target: Page) => {
      exports++;
      await target.evaluate("window.__h.out.length = 0");
      const file = target.getByRole("menubar").getByRole("menuitem", { name: "File", exact: true });
      if (await file.getAttribute("aria-expanded") !== "true") await file.click();
      await target.getByRole("menu").getByRole("menuitem", { name: /\bExport PNG\b/u }).first().click();
      const control = PNG_EXPORT_EXECUTE_SELECTOR;
      const button = target.locator(control).filter({ visible: true }).first();
      await button.waitFor({ timeout: 30_000 });
      console.log("EXECUTE", exports, await button.evaluate(element => ({ id: element.id, html: element.outerHTML.slice(0, 1000), receipts: [...document.querySelectorAll("[data-semio-command-receipt]")].map(node => node.getAttribute("data-semio-command-receipt")), inert: [...document.querySelectorAll("[inert]")].map(node => node.outerHTML.slice(0, 200)) })));
      await button.click({ timeout: 30_000 });
      for (let second = 0; second < 45; second++) {
        const state = await target.evaluate(() => {
          const h = (window as any).__h;
          return { out: h.out.map((row: any[]) => row[0]), log: h.log.slice(-6), receipts: [...document.querySelectorAll("[data-semio-command-receipt]")].map(node => node.getAttribute("data-semio-command-receipt")), notices: [...document.querySelectorAll("[data-notice-code],[role=alert],[role=status]")].map(node => ({ code: node.getAttribute("data-notice-code"), text: node.textContent?.trim().slice(0, 180) })).filter(row => row.text).slice(-12), controls: [...document.querySelectorAll('button[id*=".exportpng-" i]')].map(node => ({ id: node.id, disabled: node.getAttribute("aria-disabled"), text: node.textContent?.trim() })), operations: [...document.querySelectorAll('[id*="framework.operation."]')].map(node => ({ id: node.id, text: node.textContent?.trim().slice(0, 120) })).slice(0, 8) };
        });
        if ([0, 1, 4, 14, 29, 44].includes(second) || state.out.length) console.log("EXPORT STATE", exports, second, JSON.stringify(state));
        if (state.out.some((name: string) => /\.png$/iu.test(name))) break;
        await target.waitForTimeout(1000);
      }
      const data = await target.evaluate(`(async () => { const f=window.__h.exported(window.__h.out,0,"PNG"); if(!f)return null; const b=await f[1].arrayBuffer(); return Array.from(new Uint8Array(b)); })()`);
      assert.ok(Array.isArray(data), "No PNG reached the capture or native download path");
      return sharp(Buffer.from(data)).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    };
    await verifyReloadKeepsSaving(page, { emptyExample, exportPixels, waitForImport: async () => { throw new Error("Unused diagnostic adapter"); } });
    console.log("RELOAD SCENARIO PASSED");
  } finally { await context.close(); }
} finally { await browser.close(); server.closeAllConnections(); server.close(); }
