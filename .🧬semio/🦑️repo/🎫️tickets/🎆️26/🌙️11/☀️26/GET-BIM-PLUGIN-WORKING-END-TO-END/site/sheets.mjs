/** 🖨️ Sheet export on two builds of the site gives the same SVG and PDF: the proof that leaving files out of one changes no output.
 * usage from the repository root: bun sheets.mjs <folder> <url>... */
import { createRequire } from "node:module";
import { createHash } from "node:crypto";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { createDriver } from "../bim-editor-driver.ts";

const [out, ...urls] = process.argv.slice(2), { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] }), results = [];
let failures = 0;
for (const [index, url] of urls.entries()) {
  const folder = join(out, String(index)); mkdirSync(folder, { recursive: true });
  const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: "en-GB", acceptDownloads: true }), page = await context.newPage(), driver = createDriver(page, url, folder);
  await page.goto(url); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 120000 }); await page.waitForTimeout(12000);
  const files = {};
  /* The example has no sheet yet: one is made and a view placed on it. */
  await driver.action("plan", "createEntity", { kind: "Sheet" });
  await driver.show("sheet"); await driver.arm("Shift+V", "sheet"); await driver.click(await driver.within("sheet", 0.5, 0.5)); await driver.idle(); await driver.settle(5000);
  await page.screenshot({ path: join(folder, "sheet.png") });
  for (const format of ["svg", "pdf"]) try {
    const file = await driver.download(`Sheet.${format}`, () => driver.action("sheet", "exportSheets", { format }));
    files[format] = { bytes: file.length, head: file.subarray(0, 8).toString(), sha256: createHash("sha256").update(file.toString("latin1").replace(/\/(?:CreationDate|ModDate|ID) *(?:\([^)]*\)|\[[^\]]*\])/gu, "")).digest("hex").slice(0, 16) };
  } catch (error) { failures += 1; files[format] = String(error.message).split("\n")[0]; await page.screenshot({ path: join(folder, `${format}-failed.png`) }); }
  results.push(files); console.log(url, JSON.stringify(files));
  await context.close();
}
await browser.close();
if (results.some(result => JSON.stringify(result) !== JSON.stringify(results[0]))) { failures += 1; console.log("FAILED the builds export different sheets"); }
process.exit(failures ? 1 : 0);
