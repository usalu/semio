/** 🆘️ The buttons nobody meets in normal use: each failure is brought about and its button pressed once, with what it must do.
 * usage: failure-buttons-run.mjs <url>   ONLY=quota,blocked */
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { chromium } from "/Users/ueli/Documents/semio/node_modules/playwright/index.mjs";
import { anchorDrawing } from "./drawn-points.mjs";

const url = process.argv[2], sleep = ms => new Promise(r => setTimeout(r, ms)), flags = ["--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist"];
const shape = "#cad-play-shape .semio-world-3d-host";
const box = async page => { await page.mouse.click(680, 250); await page.keyboard.press("Shift+B"); await sleep(400); for (const [x, y] of [[95, 320], [150, 342], [150, 280]]) { await page.mouse.click(x, y); await sleep(350); } await sleep(5000); };
const pressed = async (page, name) => {
  const waiting = page.waitForEvent("download", { timeout: 20000 }).then(d => d.suggestedFilename(), () => null);
  await page.getByRole("button", { name }).first().click({ timeout: 15000 });
  return waiting;
};
const CASES = {
  /* every write to the browser's storage is over quota, in the page and in its workers */
  async quota() {
    const stub = 'if(globalThis.IDBObjectStore)for(const n of ["put","add"])IDBObjectStore.prototype[n]=()=>{throw new DOMException("full","QuotaExceededError")};';
    const browser = await chromium.launch({ channel: "chrome", headless: true, args: flags }), context = await browser.newContext({ viewport: { width: 1400, height: 900 }, acceptDownloads: true });
    await context.addInitScript(stub);
    await context.route(u => u.pathname.endsWith(".js"), async route => { const response = await route.fetch(); await route.fulfill({ response, body: `${stub}\n${await response.text()}` }); });
    try {
      const page = anchorDrawing(await context.newPage());
      await page.goto(url); await page.waitForSelector(`${shape}[data-instances-json]`, { timeout: 120000 }); await sleep(7000);
      await box(page);
      const file = await pressed(page, "Download backup");
      return [!!file, `the band of a failed save, "Download backup": ${file ?? "NOTHING DOWNLOADS"}`];
    } finally { await browser.close(); }
  },
  /* Chrome's own "block all site data", as a content setting of the profile */
  async blocked() {
    const dir = `${tmpdir()}/failure-blocked`;
    rmSync(dir, { recursive: true, force: true }); mkdirSync(`${dir}/Default`, { recursive: true });
    writeFileSync(`${dir}/Default/Preferences`, JSON.stringify({ profile: { default_content_setting_values: { cookies: 2 } } }));
    const context = await chromium.launchPersistentContext(dir, { channel: "chrome", headless: true, viewport: { width: 1400, height: 900 }, acceptDownloads: true, args: flags });
    try {
      const page = anchorDrawing(await context.newPage());
      await page.goto(url);
      const opened = await page.waitForSelector(`${shape}[data-instances-json]`, { timeout: 120000 }).then(() => true, () => false);
      if (!opened) return [false, "blocked site data: the editor does not open"];
      await sleep(7000); await box(page);
      const drawn = await page.evaluate(sel => JSON.parse(document.querySelector(sel).dataset.instancesJson).length, shape);
      const band = await page.locator("[data-semio-not-kept]").innerText().catch(() => "");
      const file = band ? await pressed(page, /Export Document|Dokument exportieren/) : null;
      return [drawn === 16 && !!band && !!file, `blocked site data: opens, ${drawn} objects after a box, band ${band ? "says it" : "MISSING"}, "Export Document": ${file ?? "NOTHING DOWNLOADS"}`];
    } finally { await context.close(); rmSync(dir, { recursive: true, force: true }); }
  },
};
let bad = 0;
for (const name of (process.env.ONLY ?? Object.keys(CASES).join()).split(",")) {
  const [good, said] = await CASES[name]().catch(error => [false, `${name}: could not run: ${error.message.split("\n")[0].slice(0, 200)}`]);
  if (!good) bad++;
  console.log(`${good ? "OK  " : "BAD "} ${said}`);
}
process.exit(bad ? 1 : 0);
