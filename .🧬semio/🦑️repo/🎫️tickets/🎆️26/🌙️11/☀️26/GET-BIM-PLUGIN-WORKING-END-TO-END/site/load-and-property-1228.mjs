/** ⏱️ Load time of the default page and the house and office examples (navigation to interface ready, and to a drawn plan and 3D window), then the time a property change takes: the wall's axis typed in Properties until its length there and the plan show it. usage: BASE=url bun load-and-property-1228.mjs <folder> [samples] */
import { createRequire } from "node:module";
import { createDriver } from "../bim-editor-driver.ts";
import { installProbe, messageBytes, summarize } from "../bim-editor-speed.ts";
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const [out, samples = "8"] = process.argv.slice(2), url = (process.env.BASE ?? "http://127.0.0.1:6346/").replace(/\/$/, "");
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
for (const example of ["", "house", "office"]) {
  const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: "en-GB" }), page = await context.newPage();
  await page.addInitScript(`(${installProbe})(${messageBytes}, false)`);
  try {
    const started = Date.now();
    await page.goto(example ? `${url}/?example=${example}` : `${url}/`); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 300000 });
    const ready = Date.now() - started;
    const plan = await page.evaluate(`__bimSpeed.firstComplete("bim-edit-plan", false, 300000)`), world = await page.evaluate(`__bimSpeed.firstComplete("bim-edit-world", true, 300000)`);
    console.log(`load ${example || "default page"}: interface ${ready} ms, plan drawn ${Math.round(plan ?? -1)} ms, 3D drawn ${Math.round(world ?? -1)} ms`);
  } catch (error) { console.log(`load ${example || "default page"}: stopped ${error.message.split("\n")[0]}`); }
  await context.close();
}
const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: "en-GB" }), page = await context.newPage(), driver = createDriver(page, url, out, "en");
page.setDefaultTimeout(30000);
try {
  await page.goto(`${url}/`); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 120000 }); await page.waitForTimeout(8000);
  const picture = await driver.surface("plan").screenshot();
  const blank = await page.evaluate(async (data) => { const image = await createImageBitmap(await (await fetch(`data:image/png;base64,${data}`)).blob()); const canvas = document.createElement("canvas"); canvas.width = image.width; canvas.height = image.height; const context = canvas.getContext("2d"); context.fillStyle = "#fff"; context.fillRect(0, 0, image.width, image.height); return canvas.toDataURL("image/png").split(",")[1]; }, picture.toString("base64"));
  await driver.fitPlan(Buffer.from(blank, "base64"), 8, 6); await driver.idle(); await page.mouse.click(...driver.at(4, 0)); await driver.properties();
  const axis = driver.node("bim-properties.axis.input"), length = driver.node("bim-properties.inferred.length"), times = [];
  await axis.waitFor({ state: "visible" });
  for (let turn = 0; turn < Number(samples); turn += 1) {
    const before = await length.innerText(); await axis.click(); await page.keyboard.press("ControlOrMeta+a"); await page.keyboard.type(`0, 0 → ${turn % 2 ? 8 : 9}, 0`);
    const started = Date.now(); await page.keyboard.press("Enter");
    while ((await length.innerText()) === before && Date.now() - started < 30000) await page.waitForTimeout(25);
    times.push(Date.now() - started); await page.waitForTimeout(1500);
  }
  console.log(`property change (wall axis to its shown length), default page: ${JSON.stringify(summarize(times, 100))} ${JSON.stringify(times)}`);
} catch (error) { console.log(`property change: stopped ${error.message.split("\n")[0]}`); await page.screenshot({ path: `${out}/property-stopped.png` }); }
await browser.close();
