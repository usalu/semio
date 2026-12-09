import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
import { fileURLToPath } from "node:url";
const out = fileURLToPath(new URL("../🗑️generated/lat/", import.meta.url));
const app = { ...APPS["3d"] };
const browser = await chromium.launch();
const x = new Ctx(app, browser, { out, shots: out });
await x.init();
await x.page.addInitScript(() => {
  const T = globalThis.__lat = { ev: [], on: false, vs: [] };
  const h = u => { let a = 0; for (const b of u) a = (a * 31 + b) | 0; return a; };
  const W = Worker.prototype.postMessage; const wk = new WeakSet();
  Worker.prototype.postMessage = function (m, ...a) {
    if (!wk.has(this)) { wk.add(this); this.addEventListener("message", e => { const d = e.data; if (T.on && d?.kind === "result") { const v = d.value; const p = v?.uiPatches ?? []; T.ev.push(["R", d.requestId, "patches=" + p.length, JSON.stringify(p.map(q => [q.surface?.surface ?? q.surface, q.revision, q.baseRevision, (q.ops ?? []).length, (q.ops ?? []).map(o => o?.length ?? o?.byteLength ?? "?").join("/")])).slice(0, 200), "status=" + JSON.stringify(v?.status), "pres=" + (v?.presence?.length ?? 0), "t=" + JSON.stringify(d.timings ?? {}).slice(0, 200)]); } }); }
    const ev = m?.events?.[0]; if (T.on && ev?.kind === "surface-visible" && T.vs.length < 2) T.vs.push(Array.from(ev.payload.viewState));
    if (T.on && m?.kind === "turn") T.ev.push(["T", m.requestId, ev?.kind ?? "-", ev?.payload?.surface?.surface ?? "", ev?.payload?.viewState ? "vs=" + ev.payload.viewState.length + ":" + h(ev.payload.viewState) : "", m.budget?.wallMs]);
    return Reflect.apply(W, this, [m, ...a]);
  };
});
try {
  console.log("boot", await x.boot(150000));
  await x.page.waitForTimeout(2000);
  await x.page.evaluate(() => { __lat.ev = []; __lat.on = true; });
  await x.page.waitForTimeout(1500);
  const vs = await x.page.evaluate(() => __lat.vs);
  const [A, B] = vs; console.log("lens", A.length, B.length);
  const d = []; for (let i = 0; i < Math.min(A.length, B.length); i++) if (A[i] !== B[i]) d.push(i);
  console.log("diff positions", d.slice(0, 60).join(","));
  const asc = (v, i) => Buffer.from(v.slice(Math.max(0, i - 40), i + 60)).toString("latin1").replace(/[^ -~]/g, ".");
  for (const i of d) { const sl = v => Buffer.from(v.slice(i - 150, i + 6)).toString("latin1").replace(/[^ -~]/g, c => "<" + c.charCodeAt(0).toString(16) + ">"); console.log("A@" + i, A[i], sl(A)); console.log("B@" + i, B[i], sl(B)); }
} catch (e) { console.log("ERR", e.stack.slice(0, 300)); } finally { await browser.close(); }
