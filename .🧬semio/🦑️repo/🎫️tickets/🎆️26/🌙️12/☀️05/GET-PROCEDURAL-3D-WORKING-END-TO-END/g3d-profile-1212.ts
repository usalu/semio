/** 🔬️ CPU-profiles (optionally after switching to example SWITCH) the page and every dedicated worker (raw CDP over the debugging port) in rotating windows and logs every page-worker crossing while the default example converges; usage: bun g3d-profile-1212.ts [seconds] [windowSeconds]; output dir PROBE_OUT. */
import { chromium } from "/Users/ueli/Documents/semio/.cache/b/d/m/j/82816453106c24a5663a/node_modules/playwright/index.mjs";
import { mkdirSync, writeFileSync } from "node:fs";
const seconds = Number(process.argv[2] ?? "60"), windowS = Number(process.argv[3] ?? "10");
const out = process.env.PROBE_OUT ?? "/tmp/profile-1212"; mkdirSync(out, { recursive: true });
const PORT = 9333;
const browser = await chromium.launch({ args: ["--js-flags=--max-old-space-size=1024", `--remote-debugging-port=${PORT}`] });
const page = await browser.newPage({ viewport: { width: 1600, height: 1000 } });
await page.addInitScript(() => {
  const log: unknown[] = []; (window as any).__hop = log; const OW = Worker; let n = 0; const o0 = performance.timeOrigin;
  const tags = (xs: any) => Array.isArray(xs) ? xs.map((x: any) => x?.tag ?? "?").join(",") : "";
  (window as any).Worker = class extends OW {
    __id: number;
    constructor(u: any, o?: any) {
      super(u, o); this.__id = ++n; const id = this.__id;
      this.addEventListener("message", (e: MessageEvent) => { const d = e.data; if (!d || d.kind !== "result") return; const v = d.value ?? {}; const t = d.timings; log.push({ t: performance.now(), w: id, dir: "rx", rid: d.requestId, st: v.status?.tag ?? "", fx: tags(v.effects), da: Array.isArray(v.effects) ? v.effects.map((x: any) => { let m = 0; const walk = (o: any, d: number) => { if (o == null || d > 4) return; if (o instanceof Uint8Array || Array.isArray(o)) { m = Math.max(m, o.length); if (!(o instanceof Uint8Array)) o.slice(0, 3).forEach((y: any) => walk(y, d + 1)); return; } if (typeof o === "string") { m = Math.max(m, o.length); return; } if (typeof o === "object") for (const k in o) walk(o[k], d + 1); }; walk(x.val, 0); return `${x.tag}:${m}`; }).join("|") : "", up: Array.isArray(v.uiPatches) ? v.uiPatches.length : -1, fuel: typeof v.fuelUsed === "bigint" ? Number(v.fuelUsed) : v.fuelUsed, tm: t ? { gIn: t.guestEnteredAtEpochMs && t.guestEnteredAtEpochMs - o0, gOut: t.guestLeftAtEpochMs && t.guestLeftAtEpochMs - o0, rep: t.repliedAtEpochMs && t.repliedAtEpochMs - o0, rcv: t.receivedAtEpochMs - o0, post: t.postedAtEpochMs && t.postedAtEpochMs - o0, polls: t.drivePolls, stop: t.driveStopped } : null }); });
    }
    postMessage(m: any, ...r: any[]) {
      try { if (m && typeof m === "object") { const req = Array.isArray(m.events) ? m.events.find((e: any) => e?.kind === "request") : undefined; log.push({ t: performance.now(), w: this.__id, dir: "tx", k: m.kind, rid: m.requestId, a: String(m.actorId ?? "").slice(-40), ev: Array.isArray(m.events) ? m.events.map((e: any) => e?.kind ?? "b").join(",") : "", cap: req?.payload?.params?.capability, req: req ? String(req.payload.req) : undefined, page: m.commandPage ? 1 : 0 }); } } catch {}
      return super.postMessage(m, ...r);
    }
  } as any;
  let pings = 0; (window as any).__pings = () => pings; const mp = MessagePort.prototype.postMessage; (MessagePort.prototype as any).postMessage = function (m: any, ...r: any[]) { pings++; return mp.call(this, m, ...r); };
});
const status = async () => page.$$eval("[role=treeitem]", els => els.filter(e => /nodes␟n:/.test(e.id)).map(e => (e.textContent ?? "").trim().replace(/^.* (Evaluated|Queued|Computing)$/, (_m, x) => x[0])).join(""));
const targets = new Map<string, { ws: WebSocket; title: string; type: string; next: number; pending: Map<number, (v: any) => void> }>();
const send = (t: { ws: WebSocket; next: number; pending: Map<number, (v: any) => void> }, method: string, params: object = {}) => new Promise<any>(res => { const id = ++t.next; t.pending.set(id, res); t.ws.send(JSON.stringify({ id, method, params })); });
const attachNew = async () => {
  const list: any[] = await (await fetch(`http://127.0.0.1:${PORT}/json/list`)).json();
  for (const x of list) {
    if (targets.has(x.id) || !["worker", "page", "shared_worker"].includes(x.type)) continue;
    const ws = new WebSocket(x.webSocketDebuggerUrl); const t = { ws, title: `${x.type}:${decodeURIComponent(x.url).slice(-50)}`, type: x.type, next: 0, pending: new Map<number, (v: any) => void>() };
    ws.onmessage = e => { const d = JSON.parse(String(e.data)); if (d.id) { t.pending.get(d.id)?.(d.result ?? d.error); t.pending.delete(d.id); } };
    t.title += `#${x.id.slice(0, 4)}`; targets.set(x.id, t); await new Promise(r => { ws.onopen = r; ws.onerror = r; });
    await send(t, "Profiler.enable"); await send(t, "Profiler.setSamplingInterval", { interval: 1000 }); await send(t, "Profiler.start");
  }
};
const summarize = (profile: any) => {
  const nodes = new Map<number, any>(profile.nodes.map((n: any) => [n.id, n])); const self = new Map<string, number>(); const cat: Record<string, number> = {}; let total = 0;
  profile.samples.forEach((id: number, i: number) => { const dt = (profile.timeDeltas[i] ?? 0) / 1000; const f = nodes.get(id).callFrame; const key = `${f.functionName || "(anon)"} ${f.url.slice(-70)}:${f.lineNumber}`; total += dt; self.set(key, (self.get(key) ?? 0) + dt); const c = f.functionName.startsWith("wasm-function") || f.url.endsWith(".wasm") ? "wasm" : f.functionName.startsWith("(") ? f.functionName : `js:${f.url.split("/").pop()?.split("?")[0]?.slice(-40) ?? ""}`; cat[c] = (cat[c] ?? 0) + dt; });
  return { totalMs: Math.round(total), cat: Object.fromEntries(Object.entries(cat).map(([k, v]) => [k, Math.round(v)])), top: [...self.entries()].sort((a, b) => b[1] - a[1]).slice(0, 40).map(([k, v]) => `${Math.round(v)}ms ${k}`) };
};
await page.goto("http://127.0.0.1:6018/");
await page.waitForSelector("[id='framework.panel.artifact']", { timeout: 120000 });
await page.waitForTimeout(8000);
const skip = page.locator("[id='ui.introduction.skip']"); if (await skip.count()) await skip.click().catch(() => {});
await page.evaluate(() => { (window as any).__hop.length = 0; });
if (process.env.SWITCH) { await page.locator("[id='playground.navbar.fixture']").click(); await page.locator("[role='option']").filter({ hasText: new RegExp(process.env.SWITCH, "i") }).first().click(); }
await page.locator("[id='framework.panel.artifact']").click();
const t0 = Date.now(); const t0perf: number = await page.evaluate(() => performance.now());
await attachNew();
const windows: Record<string, unknown>[] = []; const timeline: string[] = []; let lastWindow = Date.now(), lastStatus = "";
while (Date.now() - t0 < seconds * 1000) {
  await page.waitForTimeout(1000); await attachNew();
  const s = await status(); if (s !== lastStatus) { timeline.push(`t+${((Date.now() - t0) / 1000).toFixed(1)}s ${s}`); lastStatus = s; }
  if (Date.now() - lastWindow >= windowS * 1000) {
    const w: Record<string, unknown> = { at: Math.round((Date.now() - t0) / 1000), status: s, pings: await page.evaluate(() => (window as any).__pings()) };
    for (const [, t] of targets) { const r = await send(t, "Profiler.stop"); if (r?.profile) w[t.title] = summarize(r.profile); await send(t, "Profiler.start"); }
    windows.push(w); lastWindow = Date.now();
  }
}
const hop = await page.evaluate(() => (window as any).__hop);
writeFileSync(`${out}/hop.json`, JSON.stringify({ t0perf, hop }));
writeFileSync(`${out}/windows.json`, JSON.stringify(windows, null, 1));
writeFileSync(`${out}/timeline.txt`, timeline.join("\n") + "\n");
console.log(timeline.join("\n"));
await browser.close();
process.exit(0);
