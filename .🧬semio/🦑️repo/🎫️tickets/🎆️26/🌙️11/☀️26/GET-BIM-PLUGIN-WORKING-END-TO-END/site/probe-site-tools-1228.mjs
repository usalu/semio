/** 🏔️ Building pad, revision cloud and terrain, each in a fresh empty project with four walls, armed through the menu bar as a person does: does the model hold one afterwards, and what does the editor say? usage: BASE=url bun probe-site-tools-1228.mjs <folder> */
import { createRequire } from "node:module";
import { createDriver } from "../bim-editor-driver.ts";
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const out = process.argv[2], url = (process.env.BASE ?? "http://127.0.0.1:6346/").replace(/\/$/, "");
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
for (const [name, id, from, to] of [["building-pad", "armBuildingPad", [1, 1], [4, 4]], ["revision-cloud", "armRevisionCloud", [5, 1], [8, 4]], ["terrain", "createEntity"]]) {
  const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: "en-GB", acceptDownloads: true }), page = await context.newPage(), driver = createDriver(page, url, out, "en"), lines = [];
  page.setDefaultTimeout(10000); page.on("console", (line) => ["error", "warning"].includes(line.type()) && lines.push(line.text().slice(0, 250)));
  const said = async () => JSON.stringify([...new Set(await page.locator('[data-slot="window-tool-step"], [role="alert"]').allInnerTexts())].filter((text) => text && text !== "No problems")).slice(0, 300);
  try {
    await driver.boot(); await driver.drawOuterWalls(); await driver.idle();
    let row = null;
    for (const menu of ["create", "tools", "actions", "view", "edit", "file", "window"]) {
      await page.locator(`[id="ui.menuBar.${menu}"]`).first().click(); await page.waitForTimeout(400);
      const found = page.locator(`[role="menu"] [id="window-action.${id}"], [role="menu"] [id^="command."][id$=".${id}"]`).first();
      if (await found.count()) { row = found; console.log(`${name}: offered in the ${menu} menu as ${JSON.stringify(await found.innerText())}`); break; }
      await page.keyboard.press("Escape"); await page.waitForTimeout(200);
    }
    if (!row) { console.log(`${name}: no menu offers ${id}`); await context.close(); continue; }
    await row.click(); await page.waitForTimeout(1500);
    if (from) { console.log(`${name}: armed ${await said()}`); await driver.drag(driver.at(...from), driver.at(...to)); }
    else { const kind = page.locator(`[id$=".${id}.arg.kind.input"], [id$=".${id}-kind"]`).first(); await kind.click(); await page.getByRole("option", { name: "Terrain", exact: true }).first().click(); const execute = page.locator(`[id$=".${id}.execute"], [id$=".${id}-execute"]`).first(); if (await execute.isVisible()) await execute.click(); }
    await page.waitForTimeout(4000); console.log(`${name}: says ${await said()}`); await page.screenshot({ path: `${out}/${name}.png` });
    if (from) { await page.mouse.move(...driver.at(2, 2), { steps: 6 }); await page.waitForTimeout(1500); console.log(`${name}: after the next pointer move says ${await said()}`); await page.screenshot({ path: `${out}/${name}-moved.png` }); }
    await driver.idle();
    const model = JSON.parse((await driver.download(`${name}.json`, () => driver.action("plan", "exportModel", { format: "json" }))).toString("utf8"));
    console.log(`${name}: the model holds ${JSON.stringify(Object.fromEntries(Object.entries(model).filter(([key]) => /pad|cloud|terrain/.test(key)).map(([key, value]) => [key, Object.keys(value).length])))} ${JSON.stringify(lines.slice(-2))}`);
  } catch (error) { console.log(`${name}: stopped ${error.message.split("\n")[0]}`); await page.screenshot({ path: `${out}/${name}-stopped.png` }); }
  await context.close();
}
await browser.close();
