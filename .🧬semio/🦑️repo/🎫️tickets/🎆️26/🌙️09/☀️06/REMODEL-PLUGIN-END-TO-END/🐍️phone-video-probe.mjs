/** 📱️ Imports one video file through the React shell's own Import Video button in a private headless browser and records notices, dispatch progress and a screenshot. Usage (repo root): node <this file> <video path> [label]; env PROBE_CHANNEL (default chrome), PROBE_URL, PROBE_WAIT_S. */
import { chromium } from "playwright";
import { mkdirSync, writeFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const [file, label = basename(file)] = process.argv.slice(2);
const out = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated", "phone-video");
mkdirSync(out, { recursive: true });
const browser = await chromium.launch({ headless: true, channel: process.env.PROBE_CHANNEL ?? "chrome", args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", "--use-angle=metal"] });
const page = await (await browser.newContext({ viewport: { width: 1600, height: 1000 } })).newPage();
const started = Date.now();
const lines = [];
const log = (line) => { const stamped = `${((Date.now() - started) / 1000).toFixed(1)} ${line}`; lines.push(stamped); console.log(stamped); };
page.on("console", (message) => { if (["error", "warning"].includes(message.type())) log(`console ${message.type()} ${message.text().slice(0, 300)}`); });
page.on("pageerror", (error) => log(`pageerror ${String(error).slice(0, 600)}`));
await page.goto(process.env.PROBE_URL ?? "http://127.0.0.1:60345/", { waitUntil: "commit", timeout: 120000 });
const button = page.getByRole("button", { name: new RegExp(process.env.PROBE_BUTTON ?? "Import Video|Video importieren") }).first();
const media = page.getByRole("button", { name: /^(Media|Medien)$/ }).first();
try {
  await media.waitFor({ state: "visible", timeout: 90000 });
  await page.waitForTimeout(3000);
  if (!(await button.isVisible())) await media.click();
  if (!(await button.waitFor({ state: "visible", timeout: 8000 }).then(() => true, () => false))) {
    await page.getByRole("button", { name: /^(Command|Befehl)$/ }).first().click();
    const transfer = page.getByRole("tab", { name: /Transfer|Übertragung/ }).first();
    await transfer.waitFor({ state: "attached", timeout: 10000 });
    await transfer.dispatchEvent("click");
  }
  await button.waitFor({ state: "visible", timeout: 20000 });
}
catch {
  await page.screenshot({ path: join(out, `${label}-no-button.png`) });
  log(`buttons ${JSON.stringify((await page.getByRole("button").allInnerTexts()).filter(Boolean).slice(0, 80))}`);
  await browser.close();
  process.exit(2);
}
const chooser = page.waitForEvent("filechooser", { timeout: 60000 });
await button.click();
await (await chooser).setFiles(file);
log("file chosen");
const seen = new Set();
const deadline = Date.now() + Number(process.env.PROBE_WAIT_S ?? 90) * 1000;
let quiet = 0;
while (Date.now() < deadline && quiet < Number(process.env.PROBE_QUIET ?? 16)) {
  await page.waitForTimeout(500);
  const texts = await page.evaluate(() => [...[...document.querySelectorAll('[role="status"],[role="alert"],[role="progressbar"],[data-sonner-toast]')].map((node) => (node.textContent || node.getAttribute("aria-valuetext") || "").trim()), ...(document.body.innerText.match(/Streams: \d+ - Assets: \d+/g) ?? [])].filter(Boolean));
  let fresh = false;
  for (const text of texts) if (!seen.has(text)) { seen.add(text); fresh = true; log(`notice ${text.slice(0, 200)}`); }
  quiet = fresh ? 0 : quiet + 1;
}
await page.screenshot({ path: join(out, `${label}.png`) });
writeFileSync(join(out, `${label}.log`), lines.join("\n"));
await browser.close();
