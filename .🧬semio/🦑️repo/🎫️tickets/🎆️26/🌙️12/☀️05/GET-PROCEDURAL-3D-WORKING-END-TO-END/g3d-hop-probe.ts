/** ⏱️ Measures the guest worker busy share and the page script share per five seconds while the default example converges; usage: bun g3d-hop-probe.ts [seconds]; PROBE_DIAG=1 arms per-turn traces. */
import { chromium } from "/Users/ueli/Documents/semio/.cache/b/d/m/j/82816453106c24a5663a/node_modules/playwright/index.mjs";
const seconds = Number(process.argv[2] ?? "120");
const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1600, height: 1000 } });
let turns = 0, turnUs = 0, silent = 0; const per = new Map<string, [number, number]>(); const ops = new Map<string, number>();
const attach = (w: { on: Function; url(): string }) => { const id = decodeURIComponent(w.url()).slice(-40); w.on("console", (m: { text(): string }) => { const t = m.text(); const g = /guest linear memory turn=\d+ .*elapsed_us=(\d+)/.exec(t); if (g) { turns++; turnUs += Number(g[1]); const c = per.get(id) ?? [0, 0]; c[0]++; c[1] += Number(g[1]); per.set(id, c); } else if (/typed-operation silent/.test(t)) { silent++; const o = /op \d+ '(\w+)'/.exec(t); if (o) ops.set(o[1], (ops.get(o[1]) ?? 0) + 1); } }); };
page.on("worker", attach);
if (process.env.PROBE_DIAG) await page.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
const cdp = await page.context().newCDPSession(page);
await cdp.send("Performance.enable");
const metric = async (n: string) => (await cdp.send("Performance.getMetrics")).metrics.find((m: { name: string }) => m.name === n)?.value ?? 0;
await page.goto("http://127.0.0.1:6018/");
await page.waitForSelector("[id='framework.panel.artifact']", { timeout: 120000 });
await page.waitForTimeout(8000);
const skip = page.locator("[id='ui.introduction.skip']"); if (await skip.count()) await skip.click().catch(() => {});
await page.locator("[id='framework.panel.artifact']").click();
const t0 = Date.now(); let script0 = await metric("ScriptDuration"), task0 = await metric("TaskDuration");
for (let i = 0; i < seconds / 5; i++) {
  await page.waitForTimeout(5000);
  const s = await page.$$eval("[role=treeitem]", els => els.filter(e => /nodes␟n:/.test(e.id)).map(e => (e.textContent ?? "").trim().replace(/^.* (Evaluated|Queued|Computing)$/, (_m, x) => x[0]) ).join(""));
  const script = await metric("ScriptDuration"), task = await metric("TaskDuration");
  console.log(`t+${Math.round((Date.now() - t0) / 1000)}s nodes=${s} pageScript=${(script - script0).toFixed(2)}s pageTask=${(task - task0).toFixed(2)}s guestTurns=${turns} guestBusy=${(turnUs / 1e6).toFixed(2)}s silentLines=${silent} workers=${JSON.stringify([...per])} ops=${JSON.stringify([...ops])}`); per.clear(); ops.clear();
  script0 = script; task0 = task; turns = 0; turnUs = 0; silent = 0;
}
await browser.close();
