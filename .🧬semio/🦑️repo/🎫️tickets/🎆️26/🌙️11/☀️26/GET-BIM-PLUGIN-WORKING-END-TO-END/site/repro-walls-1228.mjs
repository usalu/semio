/** 🧱️ Short walls drawn one after the other (W, two typed points, Escape) until the plan window stops being drawn or `count` are done; says after each the storey's element count. usage: bun repro-walls-1228.mjs <folder> [count] [pause ms] [wall length in metres] */
import { createRequire } from "node:module";
import { createDriver } from "../bim-editor-driver.ts";
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const [out, count = "14", pause = "2500", length = "2"] = process.argv.slice(2);
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
const page = await browser.newPage({ viewport: { width: 1600, height: 1000 }, locale: "en-GB" });
page.on("console", (m) => m.type() === "error" && !/bim\.panel\.properties/.test(m.text()) && console.log(`console ${m.text().slice(0, 400)}`));
const driver = createDriver(page, (process.env.BASE ?? "http://127.0.0.1:6341/").replace(/\/$/, ""), out, "en"); page.setDefaultTimeout(8000);
await page.goto((process.env.BASE ?? "http://127.0.0.1:6341/")); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 90000 }); await page.waitForTimeout(8000);
for (let wall = 1; wall <= Number(count); wall += 1) {
  try {
    await driver.focus("plan"); await driver.arm("w");
    const y = -2 - wall; await driver.enter(`0, ${y}`); await driver.enter(`${length}, ${y}`); await page.keyboard.press("Escape"); await page.waitForTimeout(Number(pause));
    const step = await page.locator('[data-slot="window-tool-step"], [data-slot="window-tool-result"]').allInnerTexts();
    console.log(`wall ${wall}: ${step.join(" ").match(/\d+ elements/)?.[0] ?? "no status"}; notes ${JSON.stringify(driver.notes.splice(0))}`);
    if (await page.getByText("This view could not be drawn").count()) throw new Error("the plan is not drawn any more");
  } catch (error) { console.log(`STOPPED at wall ${wall}: ${error.message.split("\n")[0]}`); await page.screenshot({ path: `${out}/walls-stopped.png` }); break; }
}
await page.screenshot({ path: `${out}/walls-end.png` });
await page.reload(); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 90000 }); await page.waitForTimeout(10000);
console.log(`after reload: windows ${await page.locator("[data-surface-id]").count()}, broken ${await page.getByText("This view could not be drawn").count()}`);
await page.screenshot({ path: `${out}/walls-reloaded.png` });
await browser.close();
