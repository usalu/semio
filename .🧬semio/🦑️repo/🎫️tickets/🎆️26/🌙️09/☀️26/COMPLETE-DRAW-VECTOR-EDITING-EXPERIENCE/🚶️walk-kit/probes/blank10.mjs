/** 🔁️ Chooses Blank Drawing right after ready on fresh profiles and counts the refused switches. */
import { createRequire } from "node:module";
const { chromium } = createRequire("/Users/ueli/Documents/semio/package.json")("playwright");
const [origin = "http://localhost:6070", runs = "10"] = process.argv.slice(2);
const browser = await chromium.launch({ channel: "chrome", args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
let failed = 0;
for (let run = 1; run <= Number(runs); run++) {
  const context = await browser.newContext({ locale: "en", viewport: { width: 1600, height: 1000 } }), page = await context.newPage(), errors = [];
  page.on("console", message => { if (/setActiveExample|refused|trapped/.test(message.text())) errors.push(message.text().slice(0, 220)); });
  try {
    await page.goto(`${origin}/?plugin=draw`, { waitUntil: "domcontentloaded" });
    await page.waitForFunction(() => document.documentElement.dataset.semioOsReady, undefined, { timeout: 120000 });
    const ready = Date.now(), nav = page.locator('[id="playground.navbar.fixture"]').first();
    await nav.click();
    await page.getByRole("option", { name: "Blank Drawing", exact: true }).click();
    const chose = Date.now() - ready;
    await page.waitForTimeout(8000);
    const shown = (await nav.innerText()).trim().split("\n")[0], bad = errors.length > 0 || shown !== "Blank Drawing";
    if (bad) failed++;
    console.log(`[blank10] run ${run}: chose +${chose} ms after ready, navbar "${shown}"${errors.length ? `, ${errors[0]}` : ""}`);
  } catch (error) { console.log(`[blank10] run ${run}: ${String(error.message).split("\n")[0]}`); }
  await context.close();
}
console.log(`[blank10] ${failed} of ${runs} refused or not switched`);
await browser.close();
