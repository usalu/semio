/** 💥️ The steps of `work.mjs` up to the undo after a reload, `rounds` times, saying at which step the component panicked first. usage: bun repro-cold-quote-1228.mjs <folder> [rounds]; BASE=url */
import { createRequire } from "node:module";
import { createDriver } from "../bim-editor-driver.ts";
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const [out, rounds = "4"] = process.argv.slice(2), url = (process.env.BASE ?? "http://127.0.0.1:6344/").replace(/\/$/, "");
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
for (let round = 1; round <= Number(rounds); round += 1) {
  const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: "en-GB" }), page = await context.newPage();
  page.setDefaultTimeout(10000);
  let step = "load", panic = null;
  page.on("console", (line) => { if (!panic && /semio-plugin panic|cold quote|guest-panic/.test(line.text())) { panic = step; console.log(`round ${round} PANIC during ${step}: ${line.text().replace(/\s+/g, " ").slice(0, 300)}`); } });
  const driver = createDriver(page, url, out, "en");
  const ready = async () => { await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 90000 }); await page.waitForTimeout(8000); };
  try {
    await page.goto(`${url}/`); await ready();
    step = "wall"; await driver.focus("plan"); await driver.arm("w"); await driver.enter("0, -3"); await driver.enter("4<0"); await driver.idle(); await page.waitForTimeout(1500);
    step = "door"; const area = await driver.surface("plan").boundingBox(); await driver.arm("d");
    await page.mouse.move(area.x + area.width / 2, area.y + area.height * 0.66, { steps: 6 }); await page.waitForTimeout(500); await page.mouse.click(area.x + area.width / 2, area.y + area.height * 0.66); await page.waitForTimeout(1500); await driver.idle();
    step = "counts"; const drawn = await driver.counts();
    step = "reload"; await page.waitForTimeout(5000); await page.reload(); await ready();
    step = "counts after reload"; const again = await driver.counts();
    step = "undo"; await driver.idle(); await driver.undo(1); await page.waitForTimeout(2000);
    const undone = await driver.counts();
    console.log(`round ${round}: walls ${drawn.wall}/${again.wall}/${undone.wall}, openings ${drawn.opening}/${again.opening}/${undone.opening ?? 0}, ${panic ? `panicked during ${panic}` : "no panic"}`);
  } catch (error) { console.log(`round ${round} stopped at ${step}: ${error.message.split("\n")[0]}`); await page.screenshot({ path: `${out}/round-${round}.png` }); }
  await context.close();
}
await browser.close();
