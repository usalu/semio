/** 🚫️ A browser without service workers edits from memory: a notice says so, a typed wall is stored, a reload loses it. usage: bun serviceworkerless.mjs <url> <folder> [en,de]; exit 1 names every failed check. */
import { createRequire } from "node:module";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { createDriver } from "../bim-editor-driver.ts";
const [url, out, languages = "en,de"] = process.argv.slice(2);
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
let failures = 0;
for (const language of languages.split(",")) {
  const folder = join(out, language); mkdirSync(folder, { recursive: true });
  const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: language === "de" ? "de-DE" : "en-GB", acceptDownloads: true, serviceWorkers: "block" });
  const page = await context.newPage(), errors = []; page.setDefaultTimeout(15000);
  page.on("console", (line) => line.type() === "error" && errors.push(line.text().slice(0, 200)));
  const driver = createDriver(page, url, folder, language);
  const check = (name, holds, detail = "") => { if (!holds) failures += 1; console.log(`${language} ${holds ? "ok" : "FAILED"} ${name}${detail ? ` ${detail}` : ""}`); };
  try {
    const ready = async () => { await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 120000 }); await page.waitForTimeout(8000); };
    await page.goto(url); await ready(); await page.screenshot({ path: join(folder, "start.png") });
    const said = (await page.evaluate(() => document.body.innerText)).split("\n").filter((line) => /memory|reload|not (being )?saved|Speicher|Neuladen|neu lädt|nicht gespeichert|Service/iu.test(line));
    check("a notice says nothing is kept", said.length > 0, JSON.stringify(said.slice(0, 4)));
    const before = (await driver.counts()).wall ?? 0;
    await driver.focus("plan"); await driver.arm("w"); await driver.enter("0, -3"); await driver.enter("4<0"); await driver.idle(); await page.waitForTimeout(3000);
    const drawn = (await driver.counts()).wall ?? 0; check("editing works", drawn === before + 1, `${before} to ${drawn}`);
    await page.screenshot({ path: join(folder, "drawn.png") });
    await page.reload(); await ready(); const again = (await driver.counts()).wall ?? 0; check("the reload loses the edit", again === before, `${again}, ${before} at the start`);
  } catch (error) { check("run", false, String(error.message).split("\n")[0].slice(0, 200)); await page.screenshot({ path: join(folder, "stopped.png") }).catch(() => {}); }
  console.log(`${language} console errors ${JSON.stringify([...new Set(errors)].slice(0, 4))}`);
  await context.close();
}
await browser.close();
process.exit(failures ? 1 : 0);
