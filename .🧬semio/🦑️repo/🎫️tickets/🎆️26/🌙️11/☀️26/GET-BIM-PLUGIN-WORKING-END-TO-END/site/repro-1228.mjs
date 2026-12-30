/** 🔁️ Minimal reproductions: a wall drawn, optionally the Properties panel opened and/or an IFC export, then a reload. usage: bun repro-1228.mjs <folder> <steps: wall,panel,export,reload,…> */
import { createRequire } from "node:module";
import { createDriver } from "../bim-editor-driver.ts";
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const [out, steps] = process.argv.slice(2);
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
const page = await browser.newPage({ viewport: { width: 1600, height: 1000 }, locale: "en-GB", acceptDownloads: true });
const t0 = Date.now(), say = (text) => console.log(((Date.now() - t0) / 1000).toFixed(1), text);
page.on("console", (m) => ["error", "warning"].includes(m.type()) && say(`console ${m.type()} ${m.text().slice(0, 500)}`));
page.on("pageerror", (e) => say(`pageerror ${e.message.slice(0, 300)}`));
const driver = createDriver(page, (process.env.BASE ?? "http://127.0.0.1:6341/").replace(/\/$/, ""), out, "en"); page.setDefaultTimeout(15000);
const ready = async () => { await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 90000 }); await page.waitForTimeout(8000); };
const state = async (name) => { say(`STATE ${name} ${JSON.stringify(await page.evaluate(() => ({ surfaces: document.querySelectorAll("[data-surface-id]").length, status: [...document.querySelectorAll('[data-slot="window-tool-result"], [data-slot="window-tool-step"]')].map((e) => e.innerText.replace(/\n/g, " ")).filter(Boolean).slice(0, 2), failed: /Document restore failed|could not be loaded/.test(document.body.innerText) })))}`); await page.screenshot({ path: `${out}/${name}.png` }); };
let walls = 0;
try {
  await page.goto((process.env.BASE ?? "http://127.0.0.1:6341/")); await ready();
  let index = 0;
  for (const step of steps.split(",")) {
    say(`STEP ${step}`);
    if (step === "wall") { await driver.focus("plan"); await driver.arm("w"); walls += 1; await driver.enter(`${walls * 2}, -3`); await driver.enter(`${walls * 2}, -6`); await driver.idle(); await page.waitForTimeout(4000); }
    if (step === "panel") { await driver.properties(); await page.waitForTimeout(4000); }
    if (step === "export") { const file = await driver.download("repro.ifc", () => driver.action("plan", "exportModel", { format: "ifc4" })); say(`walls in export ${file.toString().match(/IFCWALL(STANDARDCASE)?\(/g)?.length}`); await page.waitForTimeout(2000); }
    if (step === "reload") { await page.reload(); await ready(); }
    await state(`${++index}-${step}`);
  }
} catch (error) { say(`STOPPED ${error.message.split("\n")[0]}`); await state("stopped"); }
await browser.close();
