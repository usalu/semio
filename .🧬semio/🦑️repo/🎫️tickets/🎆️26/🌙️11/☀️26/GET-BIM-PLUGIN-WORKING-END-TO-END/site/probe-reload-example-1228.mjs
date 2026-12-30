/** 🔁️ An example chosen in the header, nothing changed or (with `edit`) one wall drawn, then a reload: which document comes back? usage: BASE=url bun probe-reload-example-1228.mjs <folder> */
import { createRequire } from "node:module";
import { createDriver } from "../bim-editor-driver.ts";
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const out = process.argv[2], url = (process.env.BASE ?? "http://127.0.0.1:6346/").replace(/\/$/, "");
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
for (const edit of [false]) {
  const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: "en-GB" }), page = await context.newPage(), driver = createDriver(page, url, out, "en");
  const ready = async () => { await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 90000 }); await page.waitForTimeout(12000); };
  const shown = () => page.getByRole("combobox").filter({ hasText: /Demo House|Family House|No example/u }).first().innerText();
  await page.goto(`${url}/`); await ready();
  await page.getByRole("combobox").filter({ hasText: /Demo House/u }).first().click(); await page.getByRole("option", { name: "Family House", exact: true }).first().click(); await page.waitForTimeout(15000);
  if (edit) { await driver.focus("plan"); await driver.arm("w"); await driver.enter("20, 0"); await driver.enter("24, 0"); await driver.idle(); await page.waitForTimeout(6000); }
  const before = await shown(); await page.screenshot({ path: `${out}/before-${edit}.png` });
  await page.reload(); await ready(); await page.screenshot({ path: `${out}/after-${edit}.png` });
  console.log(`${edit ? "one wall drawn" : "nothing changed"}: before the reload ${before}, after ${await shown()} (url ${new URL(page.url()).search || "without query"})`);
  const walls = async () => Object.keys(JSON.parse((await driver.download("w.json", () => driver.action("plan", "exportModel", { format: "json" }))).toString()).walls).length;
  console.log(`walls after the reload (${await shown()}): ${await walls()}`);
  await page.getByRole("combobox").filter({ hasText: /Demo House/u }).first().click(); await page.getByRole("option", { name: "Family House", exact: true }).first().click(); await page.waitForTimeout(15000);
  console.log(`Family House chosen again: ${await walls()} walls (30 is the untouched example, 31 holds the drawn wall)`);
  await context.close();
}
await browser.close();
