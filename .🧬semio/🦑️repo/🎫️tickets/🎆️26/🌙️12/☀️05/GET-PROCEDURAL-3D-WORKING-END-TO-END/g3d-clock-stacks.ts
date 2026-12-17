/** 🕵️ Samples guest stacks of the hottest procedural import (the operation clock) while the default example converges; usage: bun g3d-clock-stacks.ts [seconds] [every]. */
import { chromium } from "/Users/ueli/Documents/semio/.cache/b/d/m/j/82816453106c24a5663a/node_modules/playwright/index.mjs";
const seconds = Number(process.argv[2] ?? "30"), every = Number(process.argv[3] ?? "50000");
const browser = await chromium.launch();
const context = await browser.newContext({ viewport: { width: 1600, height: 1000 } });
const hook = "function _lowerImportBackwardsCompat(args) {";
const probe = `function _lowerImportBackwardsCompat(args) {const __k=String(args.importFn?.name||'?');const __m=(globalThis.__imc??={});__m[__k]=(__m[__k]??0)+1;if(__k==='_trampoline49'&&__m[__k]%${every}===0){Error.stackTraceLimit=40;const __s=new Error().stack.split('\\n').filter(l=>l.includes('wasm')).map(l=>l.trim().replace(/\\(.*?:wasm-function/,'(wasm-function')).slice(0,18).join(' < ');const __h=(globalThis.__stk??={});__h[__s]=(__h[__s]??0)+1;}`;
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
await page.waitForTimeout(seconds * 1000);
for (const w of workers) {
  const stacks = await w.evaluate(() => (globalThis as any).__stk ?? null).catch(() => null);
  if (stacks) for (const [s, n] of Object.entries(stacks).sort((a: any, b: any) => b[1] - a[1]).slice(0, 8)) console.log(n, s, "\n");
}
await browser.close();
