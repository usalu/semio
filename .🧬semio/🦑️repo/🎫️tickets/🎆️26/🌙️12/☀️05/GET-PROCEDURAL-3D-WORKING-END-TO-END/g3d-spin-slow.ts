/** 🔬️ Tells count-driven from time-driven guest stalls: adds SLOW_MS to every worker-driven poll (page.route patch of the shard worker) and prints each crossing with its poll count, stop reason and wall; usage: SLOW_MS=4 bun g3d-spin-slow.ts [seconds]. */
import { chromium } from "/Users/ueli/Documents/semio/.cache/b/d/m/j/82816453106c24a5663a/node_modules/playwright/index.mjs";
const seconds = Number(process.argv[2] ?? "60"), slow = Number(process.env.SLOW_MS ?? "0");
const browser = await chromium.launch();
const context = await browser.newContext({ viewport: { width: 1600, height: 1000 } });
const hook = "result = await actor.api.poll([], undefined, undefined, msg.budget);\n          drivePolls += 1;";
let patched = 0;
await context.route(/shard-worker\.js/, async route => {
  const response = await route.fetch(); let body = await response.text();
  if (body.includes(hook)) { body = body.replace(hook, `result = await actor.api.poll([], undefined, undefined, msg.budget); ${slow > 0 ? `await new Promise(r => setTimeout(r, ${slow}));` : ""}\n          drivePolls += 1;`); patched++; }
  await route.fulfill({ response, body });
});
const page = await context.newPage();
await page.addInitScript(() => {
  const log: unknown[] = []; (window as any).__x = log; const OW = Worker;
  (window as any).Worker = class extends OW { constructor(u: any, o?: any) { super(u, o); this.addEventListener("message", (e: MessageEvent) => { const d = e.data; if (!d || d.kind !== "result") return; const t = d.timings; if (t && t.drivePolls > 3) log.push({ at: Math.round(performance.now()), polls: t.drivePolls, stop: t.driveStopped, ms: Math.round(Number(t.guestLeftAtEpochMs - t.guestEnteredAtEpochMs)), fx: Array.isArray(d.value?.effects) ? d.value.effects.map((x: any) => x.tag).join(",") : "" }); }); } } as any;
});
const status = async () => page.$$eval("[role=treeitem]", els => els.filter(e => /nodes␟n:/.test(e.id)).map(e => (e.textContent ?? "").trim().replace(/^.* (Evaluated|Queued|Computing)$/, (_m, x) => x[0])).join(""));
await page.goto("http://127.0.0.1:6018/");
await page.waitForSelector("[id='framework.panel.artifact']", { timeout: 120000 });
await page.waitForTimeout(8000);
const skip = page.locator("[id='ui.introduction.skip']"); if (await skip.count()) await skip.click().catch(() => {});
await page.evaluate(() => { (window as any).__x.length = 0; });
await page.locator("[id='framework.panel.artifact']").click();
const t0 = await page.evaluate(() => Math.round(performance.now())); const tl: string[] = []; let last = "";
for (let i = 0; i < seconds; i++) { await page.waitForTimeout(1000); const s = await status(); if (s !== last) { tl.push(`t+${i + 1}s ${s}`); last = s; } }
const x: any[] = await page.evaluate(() => (window as any).__x);
console.log("patched", patched, "slow", slow); console.log(tl.join("\n"));
for (const r of x) console.log(((r.at - t0) / 1000).toFixed(1), "polls", r.polls, r.stop, r.ms + "ms", r.fx);
await browser.close();
