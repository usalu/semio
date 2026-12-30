/** 🔍️ Zoom to fit and own zoom by hand steps with a screenshot each, and Export Drawing by the Execute button's place: `zoom-steps.mjs <out folder>`; serve on 127.0.0.1:6199. */
import { mkdirSync, writeFileSync } from "node:fs";
import { base, open, settle } from "./matrix-browser.mjs";
import { state } from "./preview-shape.mjs";
const out = process.argv[2];
mkdirSync(out, { recursive: true });
const { context, page, errors } = await open();
const steps = [];
const take = async (name, extra = {}) => { await page.screenshot({ path: `${out}/${name}.png` }); steps.push({ name, ...(await state(page)), ...extra }); console.log(JSON.stringify(steps.at(-1))); };
const wheel = async (delta) => { await page.mouse.move(1115, 455); for (let i = 0; i < 4; i++) { await page.mouse.wheel(0, delta); await page.waitForTimeout(200); } await page.waitForTimeout(3000); };
const fit = async () => {
  const boxes = [];
  for (const button of await page.getByText("Zoom to fit", { exact: true }).all()) boxes.push(await button.boundingBox());
  const box = boxes.filter((b) => b && b.x > 795)[0];
  if (!box) return { button: null, boxes: boxes.length };
  const at = [Math.round(box.x + box.width / 2), Math.round(box.y + box.height / 2)];
  await page.mouse.move(...at); await page.waitForTimeout(500);
  const hit = await page.evaluate(([x, y]) => { const e = document.elementFromPoint(x, y); return `${e?.tagName} ${e?.textContent?.trim().slice(0, 40)}`; }, at);
  await page.mouse.down(); await page.waitForTimeout(100); await page.mouse.up(); await page.waitForTimeout(3000);
  return { button: at, hit };
};
try {
  await page.goto(`${base}#/generation2d`, { timeout: 60000 });
  await settle(page, 45000);
  await take("1-settled");
  await wheel(200);
  await take("2-wheeled-out");
  await take("3-after-fit", await fit());
  await take("4-after-second-fit", await fit());
  await wheel(200);
  await take("5-own-zoom");
  await page.mouse.move(110, 483); await page.mouse.down(); await page.mouse.move(128, 483, { steps: 5 }); await page.mouse.up();
  await page.waitForTimeout(25000);
  await take("6-after-drag-own-zoom");
  await take("7-fit-after-drag", await fit());
  await page.getByText("File", { exact: true }).first().click(); await page.waitForTimeout(800);
  await page.locator('[role^="menuitem"]', { hasText: "Export Drawing" }).first().click({ timeout: 8000 }); await page.waitForTimeout(2000);
  const download = page.waitForEvent("download", { timeout: 25000 }).catch(() => null);
  const execute = await page.getByText("Execute", { exact: true }).last().boundingBox().catch(() => null);
  const at = execute ? [Math.round(execute.x + execute.width / 2), Math.round(execute.y + execute.height / 2)] : [752, 829];
  errors.length = 0;
  await page.mouse.click(...at);
  const file = await download;
  await take("8-export-drawing", { execute: at, file: file?.suggestedFilename() ?? null, errors: errors.map((e) => e.slice(0, 200)).slice(0, 4), notices: await page.evaluate(() => [...new Set(document.body.innerText.match(/[^\n]*(refus|could not|export|Export)[^\n]{0,80}/g) ?? [])].slice(0, 6)) });
} catch (error) {
  steps.push({ failure: String(error).slice(0, 300) });
  console.log(String(error).slice(0, 300));
}
writeFileSync(`${out}/report.json`, JSON.stringify(steps, null, 1));
await context.close();
