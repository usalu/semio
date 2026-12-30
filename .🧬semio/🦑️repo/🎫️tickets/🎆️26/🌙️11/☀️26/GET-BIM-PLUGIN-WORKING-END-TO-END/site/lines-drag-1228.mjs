/** 📐️ A dimension, a spot elevation and a detail line in an empty project, pictured in the light and the dark scheme; then a wall dragged and the model exported at once: does the export hold the dragged place? usage: BASE=url bun lines-drag-1228.mjs <folder> */
import { createRequire } from "node:module";
import { createDriver } from "../bim-editor-driver.ts";
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const out = process.argv[2], url = (process.env.BASE ?? "http://127.0.0.1:6349/").replace(/\/$/, "");
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
for (const scheme of ["light", "dark"]) {
  const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: "en-GB", colorScheme: scheme, acceptDownloads: true }), page = await context.newPage(), driver = createDriver(page, url, out, "en"); page.setDefaultTimeout(10000);
  const arm = async (id) => { for (const menu of ["create", "tools", "actions", "edit", "view"]) { await page.locator(`[id="ui.menuBar.${menu}"]`).click(); await page.waitForTimeout(400); const row = page.locator(`[role="menu"] [id="window-action.${id}"], [role="menu"] [id^="command."][id$=".${id}"]`).first(); if (await row.count()) { await row.click(); await page.waitForTimeout(1200); return; } await page.keyboard.press("Escape"); } throw new Error(`no menu offers ${id}`); };
  const clicks = async (...points) => { for (const point of points) { await page.mouse.click(...driver.at(...point)); await page.waitForTimeout(900); } await page.waitForTimeout(2000); await driver.idle(); };
  const model = async (name) => JSON.parse((await driver.download(name, () => driver.action("plan", "exportModel", { format: "json" }))).toString());
  try {
    await driver.boot(); await driver.drawOuterWalls(); await driver.idle();
    await arm("armDimensionLinear").catch(() => arm("armDimension")).catch((error) => console.log(error.message));
    await clicks([0, 0], [10, 0], [5, 1.5]); await driver.press("Enter");
    await arm("armSlabWalls"); await clicks([5, 3]);
    await arm("armSpotElevation"); await clicks([7, 3], [8, 4]);
    await arm("armDetailLine"); await clicks([1, 4], [4, 4]); await driver.press("Enter"); await driver.idle(); await page.waitForTimeout(3000);
    const made = await model("made.json");
    console.log(`${scheme}: dimensions ${Object.keys(made.dimensions ?? {}).length}, spots ${Object.keys(made.spots ?? {}).length}, details ${Object.keys(made.details ?? {}).length}`);
    await driver.idle(); const area = await driver.surface("plan").boundingBox();
    await page.screenshot({ path: `${out}/lines-${scheme}.png`, clip: { x: area.x, y: driver.at(0, 6)[1] - 40, width: area.width, height: driver.at(0, 0)[1] - driver.at(0, 6)[1] + 80 } });
    if (scheme === "dark") await page.screenshot({ path: `${out}/dark-all.png` });
    if (scheme === "light") {
      const axis = (m) => Object.values(m.walls).map((wall) => [wall.axis.Line.start.y, wall.axis.Line.end.y]).filter(([a, b]) => a === b).map(([a]) => a);
      const before = axis(made); await driver.focus("plan"); await page.mouse.click(...driver.at(3, 6)); await page.waitForTimeout(1500);
      const from = driver.at(3, 6), to = driver.at(3, 8); await page.mouse.move(...from); await page.mouse.down(); await page.mouse.move(...to, { steps: 8 }); await page.mouse.up();
      const released = Date.now(); const soon = await model("after-drag.json"); const took = Date.now() - released; await page.waitForTimeout(5000); const later = await model("later.json");
      console.log(`export right after a drag (file ${took} ms after release): wall lines at y ${JSON.stringify(before)} before, ${JSON.stringify(axis(soon))} in the export, ${JSON.stringify(axis(later))} 5 s later -> ${JSON.stringify(axis(soon)) === JSON.stringify(axis(later)) && JSON.stringify(axis(later)) !== JSON.stringify(before) ? "ok" : "FAILED"}`);
      await page.screenshot({ path: `${out}/dragged.png` });
    }
  } catch (error) { console.log(`${scheme}: stopped ${error.message.split("\n")[0]}`); await page.screenshot({ path: `${out}/${scheme}-stopped.png` }); }
  await context.close();
}
await browser.close();
