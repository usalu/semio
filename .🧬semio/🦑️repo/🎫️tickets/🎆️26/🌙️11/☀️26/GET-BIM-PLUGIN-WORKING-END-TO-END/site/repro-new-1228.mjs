/** 🆕️ File > New…, template "Empty project", Execute, `rounds` times on fresh visits (with `RELOAD=1` on a second load of the same visit): did an empty project open? usage: BASE=url bun repro-new-1228.mjs <folder> [rounds] [seconds after ready] */
import { createRequire } from "node:module";
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const [out, rounds = "6", wait = "8"] = process.argv.slice(2), url = process.env.BASE ?? "http://127.0.0.1:6345/";
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
for (let round = 1; round <= Number(rounds); round += 1) {
  const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: "en-GB" }), page = await context.newPage(), lines = [];
  page.setDefaultTimeout(6000); page.on("console", (line) => ["error", "warning"].includes(line.type()) && lines.push(line.text().slice(0, 300)));
  let step = "load";
  try {
    await page.goto(url); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 90000 }); await page.waitForTimeout(Number(wait) * 1000);
    if (process.env.RELOAD) { step = "reload"; await page.goto(url); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 90000 }); await page.waitForTimeout(Number(wait) * 1000); }
    step = "menu"; await page.locator('[id="ui.menuBar.file"]').click(); await page.getByRole("menuitem", { name: /(^|\s)(New|Neu)…/u }).first().click();
    step = "template"; const template = page.locator('[id="command.os.os.newDocument.arg.template.input"]').first(); await template.click();
    step = "blank"; await page.locator('[role="option"][data-value="blank"]').first().click();
    step = "execute"; await page.locator('[id="command-os.os.newDocument-execute"]').first().click(); await page.waitForTimeout(1200); await page.screenshot({ path: `${out}/new-${round}-1s.png` }); await page.waitForTimeout(10800);
    const demo = await page.getByRole("combobox").filter({ hasText: /Demo House/u }).count();
    await page.screenshot({ path: `${out}/new-${round}-after.png` });
    console.log(`round ${round}: title ${await page.locator("[data-semio-document-name]").first().innerText()}; ${demo ? "FAILED, the picker still says Demo House" : "ok, the Demo House is gone"}${demo ? ` ${JSON.stringify(lines.slice(-4))}` : ""}`);
    if (demo) await page.screenshot({ path: `${out}/new-${round}.png` });
  } catch (error) { console.log(`round ${round}: stopped at ${step}: ${error.message.split("\n")[0]} ${JSON.stringify(lines.slice(-3))}`); await page.screenshot({ path: `${out}/new-${round}.png` }); }
  await context.close();
}
await browser.close();
