/** ⌨️ The first key typed while the wall tool runs opens the entry line: is that key kept? Arms W `rounds` times, types `12, 3` with `gap` ms between keys, reads the field. usage: bun repro-first-key-1228.mjs [rounds] [gap ms] */
import { createRequire } from "node:module";
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const [rounds = "12", gap = "90"] = process.argv.slice(2), url = process.env.BASE ?? "http://127.0.0.1:6342/";
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
const page = await browser.newPage({ viewport: { width: 1600, height: 1000 }, locale: "en-GB" });
await page.goto(url); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 90000 }); await page.waitForTimeout(8000);
const box = await page.locator('[data-surface-id="window:bim-edit-plan"]').boundingBox(), seen = [];
for (let round = 0; round < Number(rounds); round += 1) {
  await page.keyboard.press("Escape"); await page.keyboard.press("Escape");
  await page.mouse.click(box.x + box.width * 0.96, box.y + box.height * 0.2); await page.waitForTimeout(800);
  await page.keyboard.press("w"); await page.waitForTimeout(500);
  await page.keyboard.type("12, 3", { delay: Number(gap) }); await page.waitForTimeout(800);
  seen.push(await page.evaluate(() => { const field = document.getElementById("bim-edit-plan.entry"); return field ? field.value : "(no field) " + (document.querySelector('[data-slot="window-tool-step"]')?.innerText.match(/Typed: [^\n]*/)?.[0] ?? ""); }));
}
console.log(`gap ${gap} ms:`, JSON.stringify(seen));
await browser.close();
