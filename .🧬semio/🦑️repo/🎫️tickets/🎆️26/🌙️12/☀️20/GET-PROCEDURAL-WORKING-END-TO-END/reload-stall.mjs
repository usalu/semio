/** 🔁️ Six (or RELOADS) reloads of a saved 2D document: how often the preview stays undrawn after 40 s, and whether Cancel plus Evaluate again, or a small slider move, rescues it (alternating): `reload-stall.mjs <out folder>`; serve on 127.0.0.1:6199. */
import { mkdirSync, writeFileSync } from "node:fs";
import { base, open, settle, swapGate } from "./matrix-browser.mjs";
import { state } from "./preview-shape.mjs";
const out = process.argv[2];
mkdirSync(out, { recursive: true });
const { context, page, errors } = await open();
const rows = [];
const until = async (limit) => {
  const started = Date.now();
  await page.getByRole("combobox").first().waitFor({ timeout: 60000 });
  let seen;
  while (Date.now() - started < limit) {
    seen = await state(page);
    if (seen.drawn && !seen.pill) return { seconds: (Date.now() - started) / 1000, ...seen };
    await page.waitForTimeout(1000);
  }
  return { seconds: null, ...seen };
};
const drag = async (from, to) => { await page.mouse.move(from, 483); await page.mouse.down(); await page.mouse.move(to, 483, { steps: 5 }); await page.mouse.up(); };
let stuck = 0;
try {
  await page.goto(`${base}#/generation2d`, { timeout: 60000 });
  await settle(page, 45000);
  await drag(110, 128);
  rows.push({ step: "saved", ...(await until(40000)) });
  await page.waitForTimeout(4000);
  for (let reload = 1; reload <= Number(process.env.RELOADS ?? 6); reload++) {
    swapGate();
    errors.length = 0;
    await page.reload();
    const row = { reload, ...(await until(40000)) };
    if (row.seconds === null) {
      await page.screenshot({ path: `${out}/stuck-${reload}.png` });
      row.errors = [...new Set(errors.map((e) => e.slice(0, 160)))].slice(0, 4);
      if (stuck++ % 2 === 0) {
        row.method = "cancel+again";
        await page.getByText("Cancel", { exact: true }).first().click({ timeout: 8000 }).catch((error) => (row.cancel = String(error).slice(0, 80)));
        await page.waitForTimeout(3000);
        row.afterCancel = await state(page);
        await page.getByText("Evaluate again", { exact: true }).first().click({ timeout: 8000 }).catch((error) => (row.again = String(error).slice(0, 80)));
      } else {
        row.method = "slider move";
        await drag(128, 122);
      }
      row.rescue = await until(40000);
      await page.screenshot({ path: `${out}/rescued-${reload}.png` });
    }
    rows.push(row);
    console.log(JSON.stringify(row));
    writeFileSync(`${out}/report.json`, JSON.stringify(rows, null, 1));
  }
} catch (error) {
  rows.push({ failure: String(error).slice(0, 300) });
}
writeFileSync(`${out}/report.json`, JSON.stringify(rows, null, 1));
await context.close();
console.log(JSON.stringify({ stuck, reloads: rows.filter((r) => r.reload).length, failure: rows.find((r) => r.failure)?.failure }));
