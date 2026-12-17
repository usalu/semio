/** 🧮️ Counts the host original-turn check codes (0 ok, 1 cancelled, 3 deadline, 6 none) and the granted wall per turn checkout while the default example converges; usage: bun g3d-check-codes.ts [seconds]. */
import { chromium } from "/Users/ueli/Documents/semio/.cache/b/d/m/j/82816453106c24a5663a/node_modules/playwright/index.mjs";
const seconds = Number(process.argv[2] ?? "60");
const browser = await chromium.launch();
const context = await browser.newContext({ viewport: { width: 1600, height: 1000 } });
const hook = "function originalCheck() { if (!originalTurn) return 6; if (originalTurn.cancelled) return 1; if (operationClockUs() >= originalTurn.deadlineUs) return 3; return 0; }";
const probe = "function originalCheck() { const __r = (() => { if (!originalTurn) return 6; if (originalTurn.cancelled) return 1; if (operationClockUs() >= originalTurn.deadlineUs) return 3; return 0; })(); const __c = (globalThis.__chk ??= {}); __c[__r] = (__c[__r] ?? 0) + 1; return __r; }";
const hook2 = "function __checkoutOriginal(turn) {";
const probe2 = "function __checkoutOriginal(turn) { const __g = (globalThis.__grant ??= { n: 0, left: [] }); __g.n++; try { const l = Number(turn.deadlineUs - operationClockUs()); if (__g.left.length < 4000) __g.left.push(l); } catch {}";
let patched = 0;
await context.route(/\.js(\?|$)/, async route => {
  const response = await route.fetch();
  let body = await response.text();
  if (body.includes(hook)) { body = body.replace(hook, probe).replace(hook2, probe2); patched++; }
  await route.fulfill({ response, body });
});
const page = await context.newPage();
const workers: any[] = [];
page.on("worker", w => workers.push(w));
await page.goto("http://127.0.0.1:6018/");
await page.waitForSelector("[id='framework.panel.artifact']", { timeout: 60000 });
await page.waitForTimeout(8000);
const skip = page.locator("[id='ui.introduction.skip']"); if (await skip.count()) await skip.click().catch(() => {});
await page.locator("[id='framework.panel.artifact']").click();
console.log("patched", patched);
for (let t = 10; t <= seconds; t += 10) {
  await page.waitForTimeout(10000);
  for (const w of workers) {
    const r = await w.evaluate(() => { const g = (globalThis as any).__grant; const l = g?.left ?? []; const s = [...l].sort((a: number, b: number) => a - b); return (globalThis as any).__chk ? { chk: (globalThis as any).__chk, turns: g?.n, p10: s[Math.floor(s.length * .1)], p50: s[Math.floor(s.length * .5)], p90: s[Math.floor(s.length * .9)], neg: l.filter((x: number) => x <= 0).length, of: l.length } : null; }).catch(() => null);
    if (r) console.log(`t+${t}s`, JSON.stringify(r));
  }
}
await browser.close();
