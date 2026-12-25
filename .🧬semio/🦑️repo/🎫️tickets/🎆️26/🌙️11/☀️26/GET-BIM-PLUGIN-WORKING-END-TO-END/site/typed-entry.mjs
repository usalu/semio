/** ⌨️ Points typed key by key into the plan's entry line as a person writes them, in English and German: two points make a wall, the stored axis is read from an IFC4 export. German writes a decimal comma and parts
 * the coordinates with a semicolon. usage from the repository root: bun typed-entry.mjs <url> <folder> [en,de]; exit 1 names every failed check. */
import { createRequire } from "node:module";
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { createDriver } from "../bim-editor-driver.ts";
import { readHouse } from "./ifc-walls.mjs";

/** 🧾️ Languages, the two typed points, the gap between keys in milliseconds and the axis they mean. */
const CASES = [
  { id: "typed-with-space", languages: ["en", "de"], points: ["7, 3", "7, 5"], gap: 120, axis: [7, 3, 7, 5] },
  { id: "typed-without-space", languages: ["en"], points: ["9,3", "9,5"], gap: 120, axis: [9, 3, 9, 5] },
  { id: "typed-at-once-without-notice", languages: ["en"], points: ["11,3", "11,5"], gap: 0, axis: [11, 3, 11, 5] },
  { id: "decimal-point", languages: ["en", "de"], points: ["12.5, 3", "12.5, 5.25"], gap: 120, axis: [12.5, 3, 12.5, 5.25] },
  { id: "decimal-comma", languages: ["de"], points: ["7,5; 3", "7,5; 5"], gap: 120, axis: [7.5, 3, 7.5, 5] },
];
const [url, out, languages = "en,de"] = process.argv.slice(2), failed = [];
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
for (const language of languages.split(",")) for (const row of CASES.filter((one) => one.languages.includes(language))) {
  const folder = resolve(out, language); mkdirSync(folder, { recursive: true });
  const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: language === "de" ? "de-DE" : "en-GB", acceptDownloads: true });
  await context.addInitScript(() => { window.noticed = false; new MutationObserver(() => { if (/changed while|währenddessen|zwischenzeitlich|inzwischen geändert|wurde geändert/u.test(document.body?.innerText ?? "")) window.noticed = true; }).observe(document, { subtree: true, childList: true, characterData: true }); });
  const page = await context.newPage(), driver = createDriver(page, url, folder, language); page.setDefaultTimeout(10000);
  let holds = false, actual = "";
  try {
    await page.goto(url); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 90000 }); await page.waitForTimeout(8000);
    await driver.focus("plan"); await driver.arm("w"); await page.waitForTimeout(1000);
    const raw = page.keyboard.type.bind(page.keyboard); page.keyboard.type = (text) => raw(text, { delay: row.gap });
    for (const point of row.points) await driver.enter(point);
    page.keyboard.type = raw;
    const hint = await page.locator('[data-slot="window-search-body"] input:visible').first().getAttribute("placeholder").catch(() => null);
    await page.waitForTimeout(3000); await page.screenshot({ path: resolve(folder, `${row.id}.png`) });
    const noticed = await page.evaluate(() => window.noticed); await driver.idle();
    const walls = Object.entries(readHouse((await driver.download(`${row.id}.ifc`, () => driver.action("plan", "exportModel", { format: "ifc4" }))).toString("utf8")).walls).filter(([id]) => !/^w-(east|north|south|west)$/u.test(id));
    const stored = walls.map(([, wall]) => wall.axis?.flat().map((value) => Math.round(value * 1000) / 1000 + 0));
    holds = stored.length === 1 && JSON.stringify(stored[0]) === JSON.stringify(row.axis) && !(row.gap === 0 && noticed);
    actual = `stored ${JSON.stringify(stored)}, notice ${noticed}, hint ${JSON.stringify(hint)}`;
  } catch (error) { actual = String(error.message).split("\n")[0].slice(0, 200); await page.screenshot({ path: resolve(folder, `${row.id}-stopped.png`) }).catch(() => {}); }
  console.log(`${language} ${holds ? "ok" : "FAILED"} ${row.id}: typed ${JSON.stringify(row.points)}, expected ${JSON.stringify(row.axis)}, ${actual}`);
  if (!holds) failed.push(`${language} ${row.id}`);
  await context.close();
}
await browser.close();
console.log(failed.length ? `[typed-entry] ${failed.length} failed: ${failed.join(", ")}` : "[typed-entry] all checks passed");
process.exit(failed.length ? 1 : 0);
