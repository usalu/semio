/** 🧪️ Serves the procedural jco module with `operationClockUs` lowered directly (no task wrapper) and logs the default example's node states and the guest's clock-import count; usage: bun g3d-clock-leaf-try.ts [seconds] [direct=1]. */
import { chromium } from "/Users/ueli/Documents/semio/.cache/b/d/m/j/82816453106c24a5663a/node_modules/playwright/index.mjs";
const seconds = Number(process.argv[2] ?? "40"), direct = (process.argv[3] ?? "1") === "1";
const browser = await chromium.launch();
const context = await browser.newContext({ viewport: { width: 1600, height: 1000 } });
await context.route(/semio_hub_procedural_component\.js/, async route => {
  const response = await route.fetch();
  let body = await response.text();
  const name = /(_trampoline(\d+))\.fnName = 'semio:framework\/pure@[0-9A-Za-z.+-]+#operationClockUs';/.exec(body);
  if (!name) throw Error("no operationClockUs trampoline");
  const start = body.indexOf(`const ${name[1]} = function(`), end = body.indexOf(`${name[1]}.fnName`, start), slice = body.slice(start, end);
  const host = /_trackHostOperation\(\(\) => ([A-Za-z_$][\w$]*)\(BigInt\.asUintN\(64, BigInt\(arg0\)\)\)\)/.exec(slice)?.[1], memory = /dataView\((memory\d+)\)/.exec(slice)?.[1];
  const wiring = new RegExp(`_guardTrap\\(\\d+, trampoline${name[2]}, (?:false|true)\\)`, "g");
  if (!host || !memory || [...body.matchAll(wiring)].length !== 1) throw Error("unexpected shape");
  const counter = `(globalThis.__clk=(globalThis.__clk??0)+1),`;
  const lowered = direct ? `((arg0, arg1) => { ${counter.slice(0,-1)}; const e = ${host}(BigInt.asUintN(64, BigInt(arg0))); const v = dataView(${memory}); if (e === null || e === undefined) { v.setInt8(arg1 >>> 0, 0, true); } else { v.setInt8(arg1 >>> 0, 1, true); v.setBigInt64((arg1 >>> 0) + 8, toUint64(e), true); } })` : undefined;
  if (lowered) body = body.replace(wiring, lowered);
  await route.fulfill({ response, body });
});
const page = await context.newPage();
const workers: any[] = [];
page.on("worker", w => workers.push(w));
const t0 = Date.now();
await page.goto("http://127.0.0.1:6018/");
await page.waitForSelector("[id='framework.panel.artifact']", { timeout: 60000 });
await page.waitForTimeout(8000);
const skip = page.locator("[id='ui.introduction.skip']"); if (await skip.count()) await skip.click().catch(() => {});
await page.locator("[id='framework.panel.artifact']").click();
const clicked = Date.now();
for (let t = 0; t < seconds * 2; t++) {
  await page.waitForTimeout(500);
  const items = await page.locator("[role='treeitem']").allInnerTexts().catch(() => []);
  const evaluated = items.filter(s => s.includes("Evaluated")).length;
  if (t % 4 === 3 || evaluated >= 7) {
    let clk = 0; for (const w of workers) clk += Number(await w.evaluate(() => (globalThis as any).__clk ?? 0).catch(() => 0));
    console.log(`t+${((Date.now() - clicked) / 1000).toFixed(1)}s evaluated=${evaluated}/${items.length} directClockCalls=${clk}`);
  }
  if (evaluated >= 7) break;
}
await browser.close();
