/** ␣️ What the entry field of the plan, 3D and section windows holds after each key of a typed point, and after pasting one. `fixed` substitutes the separator condition into the served script on the way in, nothing
 * on disk changes. usage from the repository root: bun space-probe.mjs <url> <folder> served|fixed. */
import { createRequire } from "node:module";
import { mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { createDriver } from "../bim-editor-driver.ts";

const [url, out, mode = "served"] = process.argv.slice(2), folder = resolve(out); mkdirSync(folder, { recursive: true });
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: "en-GB", permissions: ["clipboard-read", "clipboard-write"] });
let substituted = 0;
if (mode === "fixed") await context.route(/\.js(\?|$)/u, async (route) => {
  const reply = await route.fetch(), text = await reply.text();
  const body = text.replace(/return!(\w+)\.trim\(\)\|\|(\w+)&&\(!(\w+)\|\|/gu, (_, line, active, keyed) => { substituted += 1; return `return!${line}.trim()||${active}&&!/[,;<@]\\s*$/u.test(${line})&&(!${keyed}||`; });
  await route.fulfill({ response: reply, body });
});
const page = await context.newPage(); page.setDefaultTimeout(6000);
await page.addInitScript(() => window.addEventListener("keydown", (event) => { if (event.key === " ") window.spaceTaken = event.defaultPrevented; }));
const driver = createDriver(page, url, folder, "en"), wait = (ms) => page.waitForTimeout(ms), rows = [];
const windows = { plan: "bimEditPlan", world: "bimEditWorld", section: "bimEditSection" };
try {
  await page.goto(url); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 90000 }); await wait(6000);
  for (const [window, id] of Object.entries(windows)) for (const [line, how] of [["7, 3", "typed"], ["7 3", "typed"], ["7; 3", "typed"], ["7,3 ", "typed"], ["@1, 2", "typed"], ["7, 3", "pasted"]]) {
    const row = { window, line, how, keys: [] }; rows.push(row);
    try {
      await driver.show(window); await driver.idle(); await page.mouse.click(...(await driver.within(window, 0.12, 0.3))); await wait(400);
      if (window !== "section") { await driver.arm("c", window); await wait(1500); }
      row.tool = await driver.frame(window).locator('[data-slot="window-tool-announcement"]').first().innerText().catch(() => null);
      const search = driver.frame(window).locator('[data-slot="search"] input').first();
      if (!(await search.isVisible().catch(() => false))) { await driver.byId(`framework.window.${id}.search.toggle`).click(); await wait(600); }
      const field = page.locator('[data-slot="search"] input:visible').first();
      await field.click(); await page.keyboard.press("ControlOrMeta+a"); await page.keyboard.press("Backspace"); await wait(300);
      row.session = await field.evaluate((element) => element.closest('[data-slot="search"]')?.getAttribute("data-session-active") === "true");
      if (how === "pasted") { await page.evaluate((text) => navigator.clipboard.writeText(text), line); await page.keyboard.press("ControlOrMeta+v"); await wait(700); }
      else for (const key of line) {
        await page.evaluate(() => { window.spaceTaken = null; });
        await page.keyboard.type(key); await wait(300);
        row.keys.push({ key, holds: await field.inputValue().catch(() => null), ...(key === " " ? { taken: await page.evaluate(() => window.spaceTaken), said: await driver.frame(window).locator('[data-slot="window-tool-announcement"]').first().innerText().catch(() => null) } : {}) });
      }
      row.holds = await field.inputValue().catch(() => null);
    } catch (error) { row.stopped = String(error.message).split("\n")[0]; await page.screenshot({ path: join(folder, `${window}-stopped.png`) }).catch(() => {}); }
    console.log(`${mode} ${window} ${how} ${JSON.stringify(line)}: holds ${JSON.stringify(row.holds)} session ${row.session} tool ${JSON.stringify(row.tool)}${row.stopped ? ` stopped ${row.stopped}` : ""}`);
    await driver.idle().catch(() => {});
  }
} catch (error) { console.log(`stopped: ${String(error.message).split("\n")[0]}`); }
writeFileSync(join(folder, "space.json"), JSON.stringify({ mode, substituted, rows }, null, 1));
console.log(`substituted ${substituted}`);
await browser.close();
