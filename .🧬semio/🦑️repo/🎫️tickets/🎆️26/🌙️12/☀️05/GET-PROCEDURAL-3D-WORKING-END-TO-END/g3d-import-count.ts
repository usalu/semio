/** 🧮️ Counts the procedural guest's task-wrapped import calls by import function while the default example converges; usage: bun g3d-import-count.ts [seconds]. */
import { chromium } from "/Users/ueli/Documents/semio/.cache/b/d/m/j/82816453106c24a5663a/node_modules/playwright/index.mjs";
const seconds = Number(process.argv[2] ?? "40");
const browser = await chromium.launch();
const context = await browser.newContext({ viewport: { width: 1600, height: 1000 } });
const hook = "function _lowerImportBackwardsCompat(args) {";
const probe = "function _lowerImportBackwardsCompat(args) {const __k=String(args.importFn?.name||'?')+'#'+args.functionIdx;(globalThis.__imc??={})[__k]=(globalThis.__imc[__k]??0)+1;";
await context.route(/semio_hub_procedural_component\.js/, async route => {
  const response = await route.fetch();
  const body = await response.text();
  if (!body.includes(hook)) throw Error("jco shape changed");
  await route.fulfill({ response, body: body.replace(hook, probe) });
});
const page = await context.newPage();
const workers: any[] = [];
page.on("worker", w => workers.push(w));
await page.goto("http://127.0.0.1:6018/");
await page.waitForSelector("[id='framework.panel.artifact']", { timeout: 60000 });
await page.waitForTimeout(8000);
const skip = page.locator("[id='ui.introduction.skip']"); if (await skip.count()) await skip.click().catch(() => {});
await page.locator("[id='framework.panel.artifact']").click();
for (let t = 10; t <= seconds; t += 10) {
  await page.waitForTimeout(10000);
  for (const w of workers) {
    const counts = await w.evaluate(() => (globalThis as any).__imc ?? null).catch(() => null);
    if (counts) console.log(`t+${t}s`, JSON.stringify(Object.entries(counts).sort((a: any, b: any) => b[1] - a[1]).slice(0, 12)));
  }
}
await browser.close();
