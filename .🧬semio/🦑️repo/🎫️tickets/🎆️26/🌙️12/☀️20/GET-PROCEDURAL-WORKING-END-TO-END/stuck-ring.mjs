/** 💍️ Reloads a saved 2D document until the preview is stuck 30 s after a reload, then dumps `__fx.ring` before anything is touched: `stuck-ring.mjs <out folder>`; serve a ring build on 127.0.0.1:6199. */
import { mkdirSync, writeFileSync } from "node:fs";
import { base, open, settle, swapGate } from "./matrix-browser.mjs";
import { state } from "./preview-shape.mjs";
const out = process.argv[2];
mkdirSync(out, { recursive: true });
const { context, page, errors } = await open();
const result = { reloads: 0, stuck: false };
try {
  await page.goto(`${base}#/generation2d`, { timeout: 60000 });
  await settle(page, 45000);
  await page.mouse.move(110, 483); await page.mouse.down(); await page.mouse.move(128, 483, { steps: 5 }); await page.mouse.up();
  await page.waitForTimeout(25000);
  for (let reload = 1; reload <= 8 && !result.stuck; reload++) {
    swapGate();
    errors.length = 0;
    await page.reload();
    await page.getByRole("combobox").first().waitFor({ timeout: 60000 });
    await page.waitForTimeout(30000);
    const seen = await state(page);
    result.reloads = reload;
    console.log(JSON.stringify({ reload, ...seen }));
    if (seen.pill && seen.width === null) {
      result.stuck = true;
      result.state = seen;
      writeFileSync(`${out}/fx.json`, await page.evaluate(() => JSON.stringify(globalThis.__fx?.ring ?? null)));
      result.errors = [...new Set(errors.map((e) => e.slice(0, 200)))].slice(0, 6);
      await page.screenshot({ path: `${out}/stuck.png` });
    }
  }
} catch (error) {
  result.failure = String(error).slice(0, 300);
}
writeFileSync(`${out}/result.json`, JSON.stringify(result, null, 1));
await context.close();
console.log(JSON.stringify(result));
